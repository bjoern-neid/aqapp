use dioxus::prelude::*;
use crate::backend::communication::connection::connect_device;
use crate::backend::communication::connection::connect_wifi;
use crate::backend::communication::connection::scan_wifi;
use dioxus::logger::tracing; 

#[component]
pub fn Connect() -> Element {
    let mut ip_input = use_signal(|| "".to_string());
    let ip_input_clone = ip_input.clone();
    dioxus::logger::tracing::info!("Connect module");
    let mut response = use_signal(|| "Click to start a request".to_string());

    // Pw input
    let mut wifi_input = use_signal(|| "".to_string());
    let wifi_input_clone = wifi_input.clone();

    // SSID list
    let mut ssid_list = use_signal(|| Vec::<String>::new());
    let mut selected_ssid = use_signal(|| "".to_string());
    let selected_ssid_clone = selected_ssid.clone(); // <-- für späteren Zugriff im Button

    rsx! {
        div {
            class: "view-container",  
            div {
                class: "view-content form-content",
                label {
                    class: "input-label",
                    "Enter IP Address:"
                }
                input {
                    r#type: "text",
                    id: "device-ip",
                    name: "device-ip",
                    placeholder: "Enter IP here",
                    value: "{ip_input}",  
                    oninput: move |event| { ip_input.set(event.value()) },
                }
                button {
                    class: "button primary-button",
                    onclick: move |_| {

                        let ip = ip_input_clone;
                        let mut response_setter = response.clone();

                        spawn(async move {
                            // let ip = ip_input_clone;
                            match connect_device(ip.to_string()).await {
                                Ok(_) => {
                                    response_setter.set("Connection completed.".to_string());
                                }
                                Err(err_msg) => {
                                    response_setter.set(format!("Connection failed: {}", err_msg));
                                }
                            }
                        });
                    },    
                    id: "connect-button", 
                    "Connect"
                }
                button {
                    class: "button primary-button",
                    onclick: move |_| {

                        let mut ssid_list_setter = ssid_list.clone();
                        let mut response_setter = response.clone();

                        spawn(async move {
                            // let ip = ip_input_clone;
                            match scan_wifi().await {
                                Ok(ssids) => {
                                    ssid_list_setter.set(ssids);
                                    response_setter.set("WiFi scan completed.".to_string());
                                }
                                Err(err_msg) => {
                                    response_setter.set(format!("Scan failed: {}", err_msg));
                                }
                            }
                        });
                    },    
                    id: "connect-button", 
                    "Scan"
                }

                // Dropdown-Menu  SSIDs
                label {
                    class: "input-label",
                    "Available WiFi Networks:"
                }
                
                select {
                    class: "selectt",
                    onchange: move |event| {
                        selected_ssid.set(event.value());
                    },
                    option { value: "", "-- Select SSID --" }
                    { 
                        ssid_list.read().iter().map(|ssid| rsx!(
                            option {
                                key: "{ssid}",
                                value: "{ssid}",
                                "{ssid}"
                            }
                        ))
                    }
                    
                }
                // Neues Feld: WiFi Input
                label {
                    class: "input-label",
                    "Enter WiFi Password:"
                }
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
                        let password = wifi_input_clone();       // <-- Passwort als String holen
                        let ssid = selected_ssid_clone();        // <-- SSID als String holen
                        let mut response_setter = response.clone(); // <-- Response für Rückmeldung
                        let ip = ip_input_clone;
                        spawn(async move {
                            match connect_wifi(password, ssid, ip.to_string()).await { // <-- Übergabe der Strings
                                Ok(_) => tracing::info!("Wifi Connection is Ok"),
                                Err(err_msg) => tracing::info!("Wifi Connection failed"),
                            }
                        });
                    },
                    class: "button primary-button",
                    "Connect to WiFi"
                }
            }
        }
    }
}