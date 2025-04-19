use dioxus::prelude::*;
use dioxus::hooks::*; 
use rust_i18n::t;
rust_i18n::i18n!("locales");

#[component]
pub fn ActionsView() -> Element {

    // Handler für den Button
    let on_start_click = move |_| {
    };

    rsx! {
        div {
            id: "actions-view-container", 
            
            div {
                id: "actions-form",
                
                label {
                    class: "input-label",
                    "Choose actions to perform:"
                }
                
                select {
                    id: "actions-select",
                    name: "actions",
                    multiple: "true",
                    size: "5",
                    option { value: "action1", "Action 1" }
                    option { value: "action2", "Action 2" }
                    option { value: "action3", "Action 3" }
                    option { value: "action4", "Action 4" }
                    option { value: "action5", "Action 5" }
                }

                button {
                    id: "start-button",
                    onclick: on_start_click,
                    "Start"
                }
            }
        }
    }
}
