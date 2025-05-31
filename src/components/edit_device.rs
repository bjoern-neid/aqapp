use super::util::error_handling::{render_error_view, render_load_screen};
use crate::backend::communication::connection::{get_esp_status, set_server_name};
use crate::backend::persistency::aquarium::*;
use crate::backend::persistency::esp::{
    get_aquarium_mapped_to_esp, get_esp, save_esp, Esp, EspBuilder, EspStatus,
};
use crate::components::error_handling::{render_errors, render_loading_indicator};
use crate::components::input_validation::render_esp_status;
use crate::components::persistency::AquariumSelect;
use crate::components::util::input_validation::{ValidatedTextInput, ValidatedTextInputParameters};
use crate::Route;
use dioxus::prelude::*;
use rust_i18n::t;
use std::collections::HashSet;
use std::net::{IpAddr, Ipv4Addr};
use std::vec;

pub const CONNECT_DEVICE_PATH: &str = "connect";

#[component]
pub fn EditDeviceView(id: String) -> Element {
    if id.eq(CONNECT_DEVICE_PATH) {
        return render_view(Esp::new(), true);
    } else {
        if !is_storage_loaded() {
            return render_load_screen();
        }
        let device = get_esp(&id);
        match device {
            Some(esp) => {
                let builder = EspBuilder::from(&esp);
                return render_view(builder, false);
            }
            None => {
                let error_msg = t!("EditDevice_ErrorDeviceNotFound", id = id).to_string();
                return render_error_view(error_msg);
            }
        }
    }
}

fn render_view(esp: EspBuilder, is_connect_new_device: bool) -> Element {
    let mut esp_signal = use_signal(|| esp.clone());
    let mut esp_status = use_signal(|| EspStatus::Unknown);

    let new_ip: Signal<Option<String>> =
        use_signal(|| Some(esp_signal().ip.map(|ip| ip.to_string()).unwrap_or_default()));
    let ip_input_params =
        ValidatedTextInputParameters::new(t!("EditDevice_Ip").to_string(), new_ip);

    let new_name: Signal<Option<String>> = use_signal(|| esp.name);
    let name_input_params =
        ValidatedTextInputParameters::new(t!("EditDevice_Name").to_string(), new_name)
            .required(false)
            .clone();

    let initially_mapped_aquarium = get_aquarium_mapped_to_esp(&esp_signal().id);
    let initially_mapped_aquarium_signal = use_signal(|| initially_mapped_aquarium);
    let assigned_aquarium: Signal<Option<Aquarium>> =
        use_signal(|| initially_mapped_aquarium_signal());

    let mut custom_errors_signal: Signal<Vec<String>> = use_signal(Vec::new);

    let router = router();

    let mut validate_input = move || {
        let mut esp = esp_signal();
        let mut custom_errors: Vec<String> = Vec::new();

        if let Ok(ip) = new_ip().unwrap().parse::<Ipv4Addr>() {
            esp.ip(ip);
        } else {
            custom_errors.push(t!("EditDevice_ErrorIpParsing").to_string());
            custom_errors_signal.set(custom_errors);
            return false;
        }
        esp.name(new_name());
        esp_signal.set(esp);
        true
    };

    let remove_esp_from_initially_mapped_aquarium = move || {
        if let Some(mut aquarium) = initially_mapped_aquarium_signal() {
            aquarium.esps.remove(&esp_signal().id);
            save_aquarium(&aquarium);
        }
    };

    let save = move |_evt| {
        if !validate_input() {
            return;
        }
        let mut esp_builder = esp_signal();
        save_esp(&mut esp_builder.build());

        if let Some(mut aquarium) = assigned_aquarium() {
            remove_esp_from_initially_mapped_aquarium();
            aquarium.esps.insert(esp_signal().id);
            save_aquarium(&aquarium);
        } else {
            remove_esp_from_initially_mapped_aquarium();
        }

        if let Some(name) = esp_builder.name {
            spawn(async move {
                let res = set_server_name(&esp_builder.id, &name).await;
                match is_connect_new_device {
                    true => router.push(Route::DeviceWifiSetupView {
                        id: esp_signal().id,
                    }),
                    false => router.push(Route::DevicesView),
                };
            });
        }
    };

    // Reset esp status label when ip input changes
    use_effect(move || {
        new_ip();
        esp_status.set(EspStatus::Unknown);
    });

    rsx! {
        div { class: "view-container",

            form { class: "view-content form-content", onsubmit: save,

                {render_errors(custom_errors_signal())}

                if is_connect_new_device {
                    {render_device_discovery(new_ip)}
                }

                ValidatedTextInput { parameters: ip_input_params }

                ValidatedTextInput { parameters: name_input_params }

                if esp_status() != EspStatus::Unknown {
                    {render_esp_status(esp_status())}
                }

                button {
                    r#type: "button",
                    class: "button primary-button",
                    onclick: move |_| {
                        if !validate_input() {
                            esp_status.set(EspStatus::Unavailable);
                            return;
                        }
                        spawn(async move {
                            let ip = new_ip().unwrap().parse::<Ipv4Addr>().unwrap();
                            let new_status = get_esp_status(&ip).await;
                            esp_status.set(new_status);
                        });
                    },
                    {t!("EditDevice_CheckAvailability")}
                }

                AquariumSelect { selected_aquarium: assigned_aquarium }

                button { r#type: "submit", class: "button primary-button", {t!("EditDevice_Save")} }
            }
        }
    }
}

#[cfg(target_family = "wasm")]
fn render_device_discovery(mut new_ip: Signal<Option<String>>) -> Element {
    rsx! {}
}

// Known problem: Still rendered when reloading the browser page
#[cfg(not(target_family = "wasm"))]
fn render_device_discovery(mut new_ip: Signal<Option<String>>) -> Element {
    use crate::backend::communication::connection::search_for_esps;
    use crate::components::error_handling::render_error;

    let mut discovered_esps: Signal<Option<HashSet<IpAddr>>> = use_signal(|| None);
    let mut searching: Signal<bool> = use_signal(|| false);
    let mut error: Signal<Option<String>> = use_signal(|| None);

    rsx! {
        label { class: "input-label", {t!("EditDevice_FoundDevices")} }
        select {
            onchange: move |event| {
                let selected_ip = event.value();
                if selected_ip != "default" {
                    new_ip.set(Some(selected_ip));
                }
            },
            option { value: "default", {t!("EditDevice_LabelSelectDevice")} }
            {
                discovered_esps()
                    .unwrap_or_default()
                    .iter()
                    .map(|ip| {
                        let ip_string = ip.to_string();
                        rsx! {
                            option { key: "{ip_string}", value: "{ip_string}", "{ip_string}" }
                        }
                    })
            }
        }


        {
            render_loading_indicator(
                searching(),
                t!("EditDevice_SearchingForDevices").as_ref(),
            )
        }

        {render_error(error())}

        button {
            r#type: "button",
            class: "button primary-button",
            onclick: move |_| {
                searching.set(true);
                error.set(None);
                spawn(async move {
                    let discovery_result = search_for_esps().await;
                    match discovery_result {
                        Ok(servers) => {
                            discovered_esps.set(Some(servers));
                            searching.set(false);
                        }
                        Err(err) => {
                            error.set(Some(err.to_string()));
                            discovered_esps.set(None);
                        }
                    }
                    searching.set(false);
                });
            },
            {t!("EditDevice_SearchForDevices")}
        }
    }
}
