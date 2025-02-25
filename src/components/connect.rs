use dioxus::prelude::*;

#[component]
pub fn Connect() -> Element {
    rsx! {
        // Container, der das Formular zentriert
        div {
            id: "connect-form-container",  // Äußeren Container hinzufügen, um das Formular zu zentrieren
            div {
                id: "connect-form",  // Das Formular selbst
                label {
                    class: "input-label",
                    "Enter IP Address:"
                }
                input {
                    r#type: "text",
                    id: "device-ip",
                    name: "device-ip",
                    placeholder: "Enter IP here"
                }
                button {
                    id: "connect-button", 
                    "Connect"
                }
            }
        }
    }
}