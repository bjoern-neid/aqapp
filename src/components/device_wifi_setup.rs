//! This module contains the ESP WiFi configuration view component and helper functions needed by the view.

use crate::backend::communication::connection::{connect_wifi, scan_wifi};
use crate::backend::persistency::esp::{get_esp, get_esps_from_context, Esp};
use crate::backend::persistency::initialization::is_storage_loaded;
use crate::components::error_handling::{render_error_view, render_load_screen};
use dioxus::logger::tracing;
use dioxus::prelude::*;
use rust_i18n::t;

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
    let mut response = use_signal(|| "Click to start a request".to_string());
    let esp_id = use_signal(|| esp.id);

    // Pw input
    let mut wifi_input = use_signal(|| "".to_string());
    let wifi_input_clone = wifi_input.clone();

    // SSID list
    let mut ssid_list = use_signal(|| Vec::<String>::new());
    let mut selected_ssid = use_signal(|| "".to_string());

    rsx! {
        div { class: "view-container",
            div { class: "view-content form-content",
                label { class: "view-heading-label", {t!("DeviceWifiSetup_WifiSetup")} }
                button {
                    class: "button primary-button",
                    onclick: move |_| {
                        ssid_list.set(Vec::new());
                        spawn(async move {
                            response.set(t!("DeviceWifiSetup_ScanningForNetworks").to_string());
                            match scan_wifi(&esp_id(), esps_signal).await {
                                Ok(ssids) => {
                                    ssid_list.set(ssids);
                                    response.set("WiFi scan completed.".to_string());
                                }
                                Err(err_msg) => {
                                    response.set(format!("Scan failed: {}", err_msg));
                                }
                            }
                        });
                    },
                    "data-testid": "button-wifi-setup-scan",
                    id: "connect-button",
                    "Scan"
                }

                if !response().is_empty() {
                    div { {response()} }
                }

                // Dropdown-Menu  SSIDs
                label { class: "input-label", "Available WiFi Networks:" }

                select {
                    class: "select",
                    onchange: move |event| {
                        selected_ssid.set(event.value());
                    },
                    option { value: "", "-- Select SSID --" }
                    {ssid_list.read().iter().map(|ssid| rsx! {
                        option { key: "{ssid}", value: "{ssid}", "{ssid}" }
                    })}
                }
                // Neues Feld: WiFi Input
                label { class: "input-label", "Enter WiFi Password:" }
                input {
                    r#type: "text",
                    id: "user-input",
                    name: "wifi-info",
                    placeholder: "Password",
                    value: "{wifi_input}",
                    oninput: move |event| { wifi_input.set(event.value()) },
                }

                // Neuer Button: Connect to WiFi
                button {
                    onclick: move |_| {
                        let password = wifi_input_clone();
                        let ssid = selected_ssid();
                        spawn(async move {
                            match connect_wifi(password, ssid, &esp_id(), esps_signal).await {
                                Ok(_) => tracing::info!("Wifi Connection is Ok"),
                                Err(err_msg) => tracing::info!("Wifi Connection failed"),
                            }
                        });
                    },
                    "data-testid": "button-wifi-setup-connect",
                    class: "button primary-button",
                    "Connect to WiFi"
                }
            }
        }
    }
}
