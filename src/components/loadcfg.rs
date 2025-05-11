use dioxus::prelude::*;
use crate::backend::communication::configuration::load_config;

#[component]
pub fn LoadConfig() -> Element {
    let mut config_input = use_signal(|| "".to_string());
    let loadCfg = move |_| {spawn(async move {
                                                                    
                                                                    load_config(config_input.to_string()).await;
                                                                 } );
                                                };
    rsx! {
       
        div {
            class: "view-container", 
            div {
                class: "view-content form-content",  
                label {
                    class: "input-label",
                    "Choose a config file:"
                }
                input {
                    class: "file-input",
                    r#type: "file",
                    accept: ".json",
                    multiple: false,
                    onchange: move |evt|{
                        async move {
                            if let Some(file_engine) = evt.files() {
                                let files = file_engine.files();
                                for file_name in &files {
                                    if let Some(file) = file_engine.read_file_to_string(file_name).await
                                    {
                                        config_input.set(file.to_string());
                                    }
                                }
                            }
                        }
                    }

                    
                }
                button {
                    onclick: loadCfg,
                    class: "button primary-button",
                    "Upload Config"
                }
            }
        }
    }
}
