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

    let mut volume_error = use_signal(|| "".to_string());
    let mut floor_height_error = use_signal(|| "".to_string());
    let mut name_error = use_signal(|| "".to_string());

    if id.eq("add") {
        return render_view(Aquarium::new());
    }
    else {
        let aquarium = get_aquarium(id);
        match aquarium {
            Some(aquarium) => {
                let mut aquarium_builder = AquariumBuilder::from(&aquarium);
                return render_view(aquarium_builder);
            }
            None => {
                return render_error();
            }

        }
    }
}

    

fn render_view(aquarium_builder: AquariumBuilder) -> Element {

    let mut volume_error = use_signal(|| "".to_string());
    let mut floor_height_error = use_signal(|| "".to_string());
    let mut name_error = use_signal(|| "".to_string());

    let mut aquarium_builder_signal = use_signal(|| aquarium_builder.clone());
    let mut input_volume = use_signal(|| aquarium_builder.volume_liters.clone().map(|v| v.to_string()).unwrap_or("".to_string()));
    let mut input_floor_height = use_signal(|| aquarium_builder.floor_height_cm.map(|v| v.to_string()).unwrap_or("".to_string()));
    let mut input_name = use_signal(|| aquarium_builder.name.clone());

    let on_save_aquarium_click = move |_| {
        save_aquarium(&aquarium_builder_signal().build());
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
                    value: "{input_name()}",
                    oninput: move |event| {
                        let mut aquarium = aquarium_builder_signal();
                        let input_value = event.value();
                        input_name.set(input_value.clone());
                        if input_value.is_empty() {
                            name_error.set("Name must not be empty".to_string());
                        }
                        else {
                            aquarium.name(input_value);
                            aquarium_builder_signal.set(aquarium);
                            name_error.set("".to_string());
                        }
                    },
                }

                if !name_error().is_empty() {
                    div {
                        class: "input-validation-error",
                        "{name_error()}"
                    }
                }

                label {
                    class: "input-label",
                    {t!("EditAquarium_VolumeLiters")}
                }
                input {
                    r#type: "number",
                    id: "aquarium-volume",
                    name: "aquarium-volume",
                    value: "{input_volume()}",
                    oninput: move |event| {
                        let mut aquarium = aquarium_builder_signal();
                        let input_value = event.value();
                        input_volume.set(input_value.clone());
                        let parsed_value = input_value.parse::<f32>();
                        match parsed_value {
                            Ok(value) => {
                                aquarium.volume_liters(value);
                                aquarium_builder_signal.set(aquarium);
                                volume_error.set("".to_string())
                            }
                            Err(error) => {
                                volume_error.set("Volume must be a floating point number".to_string());
                            }
                        }
                    },
                }
                if !volume_error().is_empty() {
                    div {
                        class: "input-validation-error",
                        "{volume_error()}"
                    }
                }

                label {
                    class: "input-label",
                    {t!("EditAquarium_FloorHeight")}
                }
                
                input {
                    r#type: "text",
                    id: "aquarium-floor-height",
                    name: "aquarium-floor-height",
                    placeholder: "{t!(\"EditAquarium_Optional\")}",
                    value: "{input_floor_height()}",
                    oninput: move |event| {
                        let mut aquarium = aquarium_builder_signal();
                        let input_value = event.value();
                        input_floor_height.set(input_value.clone());
                        if input_value.is_empty() {
                            aquarium.floor_height_cm(None);
                            aquarium_builder_signal.set(aquarium);
                            floor_height_error.set("".to_string());
                            return;
                        }
                        let parsed_value = input_value.parse::<f32>();
                        match parsed_value {
                            Ok(value) => {
                                aquarium.floor_height_cm(Some(value));
                                aquarium_builder_signal.set(aquarium);
                                floor_height_error.set("".to_string())
                            }
                            Err(error) => {
                                floor_height_error.set("Floor height must be a floating point number".to_string());
                            }
                        }
                    },
                }

                if !floor_height_error().is_empty() {
                    div {
                        class: "input-validation-error",
                        "{floor_height_error()}"
                    }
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

fn render_error() -> Element {
    rsx! {
        p { "Not found" }
    }
}
