use dioxus::prelude::*;

#[component]
pub fn LoadConfig() -> Element {
    rsx! {
       
        div {
            id: "loadcfg-form-container", 
            div {
                id: "loadcfg-form",  
                label {
                    class: "input-label",
                    "Choose a config file:"
                }
                input {
                    r#type: "file",                   
                    id: "config-file",
                    name: "config-file",
                    accept: ".json,.xml,.yml",
                    
                }
                button {
                    id: "loadcfg-button", 
                    "Upload Config"
                }
            }
        }
    }
}
