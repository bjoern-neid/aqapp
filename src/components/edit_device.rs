//! This module contains the edit ESP view component and helper functions needed by the view.

use super::util::error_handling::{render_error_view, render_load_screen};
#[cfg(not(target_family = "wasm"))]
use crate::backend::communication::connection::search_for_esps;
use crate::backend::communication::connection::{get_esp_status, get_server_name, set_server_name};
use crate::backend::persistency::aquarium::*;
use crate::backend::persistency::device_config::{
    get_device_configs_from_context, save_device_config,
};
use crate::backend::persistency::esp::{
    get_aquarium_mapped_to_esp, get_esp, get_esps_from_context, save_esp, Esp, EspBuilder,
    EspStatus,
};
use crate::backend::persistency::initialization::is_storage_loaded;
use crate::backend::persistency::notifications::{
    get_notification_targets_from_context, save_notification_targets,
};
use crate::backend::persistency::routine::{get_routines_from_context, save_routines};
use crate::backend::utilities::is_app_compiled_for_wasm;
use crate::components::error_handling::{render_errors, render_loading_indicator};
use crate::components::input_validation::render_esp_status;
use crate::components::persistency::AquariumSelect;
use crate::components::util::input_validation::{ValidatedTextInput, ValidatedTextInputParameters};
use crate::Route;
use aqlib::schemas::devices::ds18b20::DS18B20Master;
use aqlib::schemas::devices::Devices;
use aqlib::schemas::notification::NotificationTargets;
use dioxus::prelude::*;
use rust_i18n::t;
use std::collections::BTreeMap;
use std::net::Ipv4Addr;
use std::vec;

pub const CONNECT_DEVICE_PATH: &str = "connect";

/// Renders a view containing input fields to edit an [Esp].
/// * `id` The id of the [Esp] to be edited. To add a new [Esp], [ADD_DEVICE_PATH] is to be passed.

#[component]
pub fn EditDeviceView(id: String) -> Element {
    let esps_signal = get_esps_from_context();
    if id.eq(CONNECT_DEVICE_PATH) {
        return render_view(Esp::new(), true);
    } else {
        if !is_storage_loaded() {
            return render_load_screen();
        }
        let device = get_esp(&id, esps_signal);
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
    let esps_signal = get_esps_from_context();
    let mut device_configs_signal = get_device_configs_from_context();
    let mut routines_signal = get_routines_from_context();
    let mut notification_targets_signal = get_notification_targets_from_context();

    let mut esp_signal = use_signal(|| esp.clone());
    let mut esp_status = use_signal(|| EspStatus::Unknown);

    let new_ip: Signal<Option<String>> =
        use_signal(|| Some(esp_signal().ip.map(|ip| ip.to_string()).unwrap_or_default()));
    let ip_input_params =
        ValidatedTextInputParameters::new(t!("EditDevice_Ip").to_string(), new_ip)
            .data_testid("input-esp-ip")
            .clone();

    let new_name: Signal<Option<String>> = use_signal(|| esp.name);
    let name_input_params =
        ValidatedTextInputParameters::new(t!("EditDevice_Name").to_string(), new_name)
            .required(false)
            .data_testid("input-esp-name")
            .clone();

    let initially_mapped_aquarium = get_aquarium_mapped_to_esp(&esp_signal().id);
    dioxus::logger::tracing::info!("{:?}", initially_mapped_aquarium);
    let initially_mapped_aquarium_signal = use_signal(|| initially_mapped_aquarium);
    let assigned_aquarium: Signal<Option<Aquarium>> =
        use_signal(|| initially_mapped_aquarium_signal());

    let mut custom_errors_signal: Signal<Vec<String>> = use_signal(Vec::new);
    let mut is_saving = use_signal(|| false);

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

    let mut init_local_storage_for_new_esp = move || {
        let esp_id = esp_signal().id;
        save_device_config(&esp_id, &Devices::default(), &mut device_configs_signal);
        save_routines(&esp_id, &Vec::new(), &mut routines_signal);
        save_notification_targets(
            &esp_id,
            &NotificationTargets::default(),
            &mut notification_targets_signal,
        );
    };

    let save = move |_evt| {
        spawn(async move {
            is_saving.set(true);
            if !validate_input() {
                is_saving.set(false);
                return;
            }
            let mut esp_builder = esp_signal();
            save_esp(&mut esp_builder.build(), esps_signal);

            remove_esp_from_initially_mapped_aquarium();
            if let Some(mut aquarium) = assigned_aquarium() {
                dioxus::logger::tracing::info!("Saving mapped aquarium...");
                aquarium.esps.insert(esp_signal().id);
                save_aquarium(&aquarium);
            }

            if is_connect_new_device {
                init_local_storage_for_new_esp();
            }
            if let Some(name) = esp_builder.name {
                let set_name_result = set_server_name(&esp_builder.id, &name, esps_signal).await;
                if let Err(message) = set_name_result {
                    let mut errors: Vec<String> = Vec::new();
                    errors.push(t!("EditDevice_ErrorSettingEspName", error = message).to_string());
                    custom_errors_signal.set(errors);
                    is_saving.set(false);
                    return;
                }
            }
            match is_connect_new_device {
                true => router.push(Route::DeviceWifiSetupView {
                    id: esp_signal().id,
                }),
                false => router.push(Route::DevicesView),
            };
        });
    };

    // Reset esp status label when ip input changes
    use_effect(move || {
        new_ip();
        esp_status.set(EspStatus::Unknown);
    });

    rsx! {
        div { class: "view-container",

            form { class: "view-content form-content", onsubmit: save,
                label { class: "view-heading-label", {t!("EditDevice_EspConfiguration")} }

                {render_errors(custom_errors_signal())}

                if is_connect_new_device && !is_app_compiled_for_wasm() {
                    {render_device_discovery(new_ip, new_name)}
                }

                ValidatedTextInput { parameters: ip_input_params }

                if esp_status() != EspStatus::Unknown {
                    {render_esp_status(esp_status())}
                }
                button {
                    r#type: "button",
                    class: "button primary-button",
                    onclick: move |_| {
                        esp_status.set(EspStatus::Checking);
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
                    "data-testid": "button-esp-check-availability",
                    {t!("EditDevice_CheckAvailability")}
                }

                ValidatedTextInput { parameters: name_input_params }

                AquariumSelect { selected_aquarium: assigned_aquarium }

                {render_loading_indicator(is_saving(), t!("EditDevice_SavingDevice").as_ref())}

                button {
                    r#type: "submit",
                    class: "button primary-button",
                    "data-testid": "button-esp-save",
                    {t!("EditDevice_Save")}
                }
            }
        }
    }
}

// Device discovery is not possible for web target since WASM does not support sending UDP broadcasts
#[cfg(target_family = "wasm")]
fn render_device_discovery(
    mut new_ip: Signal<Option<String>>,
    mut new_name: Signal<Option<String>>,
) -> Element {
    rsx! {}
}

#[cfg(not(target_family = "wasm"))]
fn render_device_discovery(
    mut new_ip: Signal<Option<String>>,
    mut new_name: Signal<Option<String>>,
) -> Element {
    use crate::components::error_handling::render_error;
    use std::collections::BTreeMap;

    let mut discovered_esps_ip_to_name: Signal<BTreeMap<String, String>> =
        use_signal(BTreeMap::new);
    let mut searching: Signal<bool> = use_signal(|| false);
    let mut error: Signal<Option<String>> = use_signal(|| None);

    rsx! {
        label { class: "input-label", {t!("EditDevice_FoundDevices")} }
        select {
            "data-testid": "select-edit-device-discovered-esps",
            onchange: move |event| {
                let selected_ip = event.value();
                if selected_ip != "default" {
                    new_ip.set(Some(selected_ip.clone()));
                    let name = discovered_esps_ip_to_name().get(&selected_ip).cloned();
                    new_name.set(name);
                }
            },
            option { value: "default", {t!("EditDevice_LabelSelectDevice")} }
            {
                discovered_esps_ip_to_name
                    .read()
                    .iter()
                    .map(|(ip, name)| {
                        let ip_string = ip.to_string();
                        let option_text = ip_string.clone() + " (" + name + " )";
                        rsx! {
                            option { key: "{ip_string}", value: "{ip_string}", "{option_text}" }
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
                    let discovery_result = discover_esps_with_names().await;
                    match discovery_result {
                        Ok(servers) => {
                            discovered_esps_ip_to_name.set(servers);
                            searching.set(false);
                        }
                        Err(err) => {
                            error.set(Some(err));
                            discovered_esps_ip_to_name.set(BTreeMap::new());
                        }
                    }
                    searching.set(false);
                });
            },
            "data-testid": "button-esp-search-esps",
            {t!("EditDevice_SearchForDevices")}
        }
    }
}

#[cfg(not(target_family = "wasm"))]
async fn discover_esps_with_names() -> Result<BTreeMap<String, String>, String> {
    let discovered_esps = search_for_esps().await.map_err(|err| err.to_string())?;
    let mut esps_with_names: BTreeMap<String, String> = BTreeMap::new();
    for ip in discovered_esps.iter() {
        let ip_string = ip.to_string();
        let name = get_server_name(ip_string.clone()).await;
        esps_with_names.insert(ip_string, name.unwrap_or_default());
    }
    Ok(esps_with_names)
}
