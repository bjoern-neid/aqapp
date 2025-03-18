use dioxus::prelude::*;
use crate::bf::backendfunctions::connect_device;

#[component]
pub fn Connect() -> Element {
    let mut ip_input = use_signal(|| "".to_string());
    let ip_input_clone = ip_input.clone();
    dioxus::logger::tracing::info!("Connect module");
    let mut response = use_signal(|| "Click to start a request".to_string());

    rsx! {
        div {
            id: "connect-form-container",  
            div {
                id: "connect-form",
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
                    oninput: move |event| { ip_input.set(event.value())
                    },
                }
                button {
                    onclick: move |_| {
                        // Spawn will start a task running in the background
                        spawn(async move {
                                let ip = ip_input_clone;
                                connect_device(ip.to_string()).await;
                        });
                    },    
                    id: "connect-button", 
                    "Connect"
                }
            }
        }
    }
}
