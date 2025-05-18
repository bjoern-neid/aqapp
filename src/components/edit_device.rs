use super::util::error_handling::{render_error_view, render_load_screen};
use crate::backend::calculations::aquarium::dimensions_cm_to_liters;
use crate::backend::persistency::aquarium::*;
use crate::backend::persistency::esp::{get_esp, save_esp, Esp};
use crate::components::util::input_validation::{
    retrieve_validation_messages, ValidatedFloatInput, ValidatedFloatInputParameters,
    ValidatedTextInput, ValidatedTextInputParameters,
};
use crate::Route;
use dioxus::prelude::*;
use rust_i18n::t;
use std::net::Ipv4Addr;
use validator::ValidateArgs;

#[component]
pub fn EditDeviceView(id: String) -> Element {
    if (!is_storage_loaded()) {
        return render_load_screen();
    }
    let device = get_esp(&id);
    match device {
        Some(esp) => {
            return render_view(esp);
        }
        None => {
            let error_msg = t!("EditDevice_ErrorDeviceNotFound", id = id).to_string();
            return render_error_view(error_msg);
        }
    }
}

fn render_view(esp: Esp) -> Element {
    let mut esp_signal = use_signal(|| esp.clone());

    let new_ip: Signal<Option<String>> = use_signal(|| Some(esp_signal().ip.to_string()));
    let ip_input_params =
        ValidatedTextInputParameters::new(t!("EditDevice_Ip").to_string(), new_ip);

    let mut custom_errors_signal: Signal<Vec<String>> = use_signal(Vec::new);

    let router = router();

    let mut validate_input = move || {
        let mut esp = esp_signal();
        let mut custom_errors: Vec<String> = Vec::new();

        if let Ok(ip) = new_ip().unwrap().parse::<Ipv4Addr>() {
            esp.ip = ip;
        } else {
            custom_errors.push(t!("EditDevice_ErrorIpParsing").to_string());
            custom_errors_signal.set(custom_errors);
            return false;
        }
        esp_signal.set(esp);
        true
        // TODO: Extract ping_esp function returning bool if available - use in update_status and here to check availability without saving - reset availability text via use_effect which has dependency to new_ip
    };

    rsx! {
        div { class: "view-container",

            form {
                class: "view-content form-content",
                onsubmit: move |_vent| {
                    if validate_input() {
                        save_esp(&esp_signal());
                        router.push(Route::DevicesView);
                    }
                },

                for error in custom_errors_signal().into_iter() {
                    div { class: "msg error-msg", {error} }
                }

                ValidatedTextInput { parameters: ip_input_params }

                button { r#type: "submit", class: "button primary-button", {t!("EditDevice_Save")} }
            }
        }
    }
}
