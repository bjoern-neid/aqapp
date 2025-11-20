//! This module contains the ESP WiFi configuration view component and helper functions needed by the view.

use crate::backend::communication::connection::{connect_wifi, scan_wifi};
use crate::backend::persistency::esp::{get_esp, get_esps_from_context, Esp};
use crate::backend::persistency::initialization::is_storage_loaded;
use crate::components::error_handling::{
    render_error_view, render_load_screen, render_loading_indicator, render_request_result,
};
use crate::components::input_validation::{
    TextInputType, ValidatedTextInput, ValidatedTextInputParameters,
};
use dioxus::prelude::*;
use rust_i18n::t;

const AP_SSID_DEFAULT: &str = "AQServ-default";
const AP_PASSWORD_MIN_LENGTH: i32 = 8;
const AP_PASSWORD_MAX_LENGTH: i32 = 63;

/// Renders a view containing input fields to edit the WiFi configuration of an [Esp].
#[component]
pub fn DeviceWifiSetupView(id: String) -> Element {
    let esps_signal = get_esps_from_context();
    if !is_storage_loaded() {
        return render_load_screen();
    }
    let device = get_esp(&id, esps_signal);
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
    let esps_signal = get_esps_from_context();
    dioxus::logger::tracing::info!("Device wifi setup module");
    let mut request_result: Signal<Option<Result<String, String>>> = use_signal(|| None);
    let mut is_scanning = use_signal(|| false);
    let mut is_loading = use_signal(|| false);
    let esp_id = use_signal(|| esp.id);

    // Pw input
    let password: Signal<Option<String>> = use_signal(|| None);
    let password_input_params =
        ValidatedTextInputParameters::new(t!("DeviceWifiSetup_Password").to_string(), password)
            .data_testid("input-wifi-setup-password")
            .required(false)
            .text_type(TextInputType::Password)
            .clone();

    // SSID list
    let mut ssid_list = use_signal(Vec::<String>::new);
    let mut selected_ssid = use_signal(|| None);
    let ssid_input_params =
        ValidatedTextInputParameters::new(t!("DeviceWifiSetup_SSID").to_string(), selected_ssid)
            .data_testid("input-wifi-setup-ssid")
            .clone();

    let ap_ssid: Signal<Option<String>> = use_signal(|| Some(AP_SSID_DEFAULT.to_string()));
    let ap_ssid_input_params =
        ValidatedTextInputParameters::new(t!("DeviceWifiSetup_SSID").to_string(), ap_ssid)
            .data_testid("input-wifi-setup-ap-ssid")
            .clone();
    let ap_password: Signal<Option<String>> = use_signal(|| None);
    let ap_password_input_params =
        ValidatedTextInputParameters::new(t!("DeviceWifiSetup_Password").to_string(), ap_password)
            .data_testid("input-wifi-setup-ap-password")
            .text_type(TextInputType::Password)
            .min_length(AP_PASSWORD_MIN_LENGTH)
            .max_length(AP_PASSWORD_MAX_LENGTH)
            .clone();
    let upload_wifi_config = move |_| {
        is_loading.set(true);
        request_result.set(None);
        spawn(async move {
            let connect_result = connect_wifi(
                password(),
                selected_ssid().unwrap(),
                ap_ssid().unwrap(),
                ap_password().unwrap(),
                &esp_id(),
                esps_signal,
            )
            .await
            .map(|_| t!("DeviceWifiSetup_ConnectionSuccessful").to_string());
            request_result.set(Some(connect_result));
            is_loading.set(false);
        });
    };
    rsx! {
        div { class: "view-container",
            form {
                class: "view-content form-content",
                onsubmit: upload_wifi_config,
                label { class: "view-heading-label", {t!("DeviceWifiSetup_WifiSetup")} }

                {
                    render_loading_indicator(
                        is_scanning(),
                        t!("DeviceWifiSetup_ScanningForNetworks").as_ref(),
                    )
                }
                {render_loading_indicator(is_loading(), t!("DeviceWifiSetup_Loading").as_ref())}
                {render_request_result(request_result)}

                label { class: "input-label", {t!("DeviceWifiSetup_ConnectEspToHomeNetwork")} }
                div { class: "bordered-container bordered-container-primary",
                    button {
                        class: "button primary-button",
                        r#type: "button",
                        onclick: move |_| {
                            ssid_list.set(Vec::new());
                            request_result.set(None);
                            is_scanning.set(true);
                            spawn(async move {
                                let scan_result = scan_wifi(&esp_id(), esps_signal).await;
                                let scan_result_message = scan_result
                                    .clone()
                                    .map(|_| t!("DeviceWifiSetup_ScanCompleted").to_string());
                                request_result.set(Some(scan_result_message));
                                ssid_list.set(scan_result.unwrap_or_default());
                                is_scanning.set(false);
                            });
                        },
                        "data-testid": "button-wifi-setup-scan",
                        id: "connect-button",
                        {t!("DeviceWifiSetup_Scan")}
                    }

                    // Dropdown-Menu  SSIDs
                    label { class: "input-label", {t!("DeviceWifiSetup_AvailableNetworks")} }

                    select {
                        onchange: move |event| {
                            let ssid = event.value();
                            if ssid == *"default" {
                                selected_ssid.set(None);
                            } else {
                                selected_ssid.set(Some(ssid));
                            }
                        },
                        option { value: "default", {t!("DeviceWifiSetup_SelectSsid")} }
                        {ssid_list.read().iter().map(|ssid| rsx! {
                            option { key: "{ssid}", value: "{ssid}", "{ssid}" }
                        })}
                    }
                    // Neues Feld: WiFi Input
                    ValidatedTextInput { parameters: ssid_input_params }
                    ValidatedTextInput { parameters: password_input_params }
                }
                label { class: "input-label", {t!("DeviceWifiSetup_NetworkCreatedByEsp")} }
                div { class: "bordered-container bordered-container-primary",
                    ValidatedTextInput { parameters: ap_ssid_input_params }
                    ValidatedTextInput { parameters: ap_password_input_params }
                }

                // Neuer Button: Connect to WiFi
                button {
                    r#type: "submit",
                    "data-testid": "button-wifi-setup-connect",
                    class: "button primary-button",
                    {t!("DeviceWifiSetup_ConnectToWifi")}
                }
            }
        }
    }
}
