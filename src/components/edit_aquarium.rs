use dioxus::prelude::*;
use dioxus::hooks::*; 
use dioxus_sdk::storage::use_persistent;
use rust_i18n::t;
use crate::bf::persistency::aquarium;
use crate::bf::persistency::aquarium::*;
use uuid::Uuid;

rust_i18n::i18n!("locales");

#[component]
pub fn EditAquariumView(id: String) -> Element {

    let aquarium = get_aquarium(id);
    match aquarium {
        Some(aquarium) => {
            let mut reference = use_signal(|| aquarium);

            let on_save_aquarium_click = move |_| {
                save_aquarium(reference());
            };

            rsx! {
                div {
                    id: "edit-aquariums-view-container", 
        
                    div {
                        id: "edit-aquariums-form",
        
                        label {
                            class: "input-label",
                            "Name:"
                        }
                        input {
                            r#type: "text",
                            id: "aquarium-name",
                            name: "aquarium-name",
                            placeholder: "Name",
                            value: "{reference().name}",
                            oninput: move |event| {
                                let mut aquarium = reference();
                                aquarium.name = event.value();
                                 reference.set(aquarium)
                                },
                        }

                        button {
                            id: "save-aquarium-button",
                            onclick: on_save_aquarium_click,
                            "Save"
                        }
                    }
                }
            }
        }
        None => {
            rsx! {
                p { "Not found" }
            }
        }
    }
}
