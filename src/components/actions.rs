use dioxus::prelude::*;
use dioxus::hooks::*; 
use aqlib::*;
use crate::backend::communication::actions::run_actions;
use crate::backend::communication::configuration::get_config_devices;
#[component]
pub fn ActionsView() -> Element {
    let mut ml_input = use_signal(|| "".to_string());
    let ml_input_clone = ml_input.clone();

    let mut id_input = use_signal(|| "".to_string());
    let id_input_clone = id_input.clone();
    
    use_effect(|| {
        spawn(async {
            get_config_devices().await; // get config on start of ActionView
        });
    });
    rsx! {
        div {
            class: "view-container", 
            
            div {
                class: "view-content form-content",
                
                label {
                    class: "input-label",
                    "Input Pump Id and ml:"
                }
                input {
                    r#type: "text",
                    id: "user-input",
                    name: "ID",
                    placeholder: "Simple Pump ID",
                    value: "{id_input}",
                    oninput: move |event| { id_input.set(event.value()) },
                }
                input {
                    r#type: "text",
                    id: "user-input",
                    name: "ml",
                    placeholder: "Milliliter",
                    value: "{ml_input}",
                    oninput: move |event| { ml_input.set(event.value()) },
                }


                button {
                        
                        onclick: move |_| {
                            let id: u16 = id_input_clone.to_string().parse()?;
                            let ml: u16 = ml_input_clone.to_string().parse()?;

                            spawn(async move {
                                run_actions(id, ml).await;
                            });
                            Ok(())
                        },
                        class: "button start-button",
                            "Run Action"
            }
            }
        }
    }
}
