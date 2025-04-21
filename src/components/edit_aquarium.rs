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
            let mut aquarium_signal = use_signal(|| aquarium);

            let on_save_aquarium_click = move |_| {
                save_aquarium(aquarium_signal());
            };

            rsx! {
                div {
                    id: "edit-aquarium-view-container", 
        
                    div {
                        id: "edit-aquarium-form",
        
                        label {
                            class: "input-label",
                            {t!("EditAquarium_Name")}
                        }
                        input {
                            r#type: "text",
                            id: "aquarium-name",
                            name: "aquarium-name",
                            value: "{aquarium_signal().name}",
                            oninput: move |event| {
                                let mut aquarium = aquarium_signal();
                                aquarium.name = event.value();
                                aquarium_signal.set(aquarium)
                                },
                        }

                        label {
                            class: "input-label",
                            {t!("EditAquarium_VolumeLiters")}
                        }
                        input {
                            r#type: "number",
                            id: "aquarium-volume",
                            name: "aquarium-volume",
                            value: "{aquarium_signal().volume_liters}",
                            oninput: move |event| {
                                let mut aquarium = aquarium_signal();
                                aquarium.volume_liters = event.value().parse::<f32>().unwrap();
                                aquarium_signal.set(aquarium)
                            },
                        }

                        label {
                            class: "input-label",
                            {t!("EditAquarium_FloorHeight")}
                        }
                        
                        input {
                            r#type: "number",
                            id: "aquarium-floor-height",
                            name: "aquarium-floor-height",
                            placeholder: "{t!(\"EditAquarium_Optional\")}",
                            value: "{aquarium_signal().floor_height_cm.map(|v| v.to_string()).unwrap_or(\"\".to_string())}",
                            oninput: move |event| {
                                let mut aquarium = aquarium_signal();
                                let input_height = event.value().parse::<f32>().ok();
                                aquarium.floor_height_cm = input_height;
                                aquarium_signal.set(aquarium)
                            },
                        }

                        button {
                            id: "save-aquarium-button",
                            onclick: on_save_aquarium_click,
                            {t!("EditAquarium_Save")}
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
