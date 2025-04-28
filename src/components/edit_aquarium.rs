use dioxus::prelude::*;
use rust_i18n::t;
use crate::bf::persistency::aquarium::*;
use crate::components::util::input_validation::{ValidatedTextInput};
use crate::Route;

rust_i18n::i18n!("locales");

pub const ADD_AQUARIUM_PATH: &str = "add";

#[component]
pub fn EditAquariumView(name: String) -> Element {

    if name.eq(ADD_AQUARIUM_PATH) {
        return render_view(Aquarium::new());
    }
    else {
        let aquarium = get_aquarium(&name);
        match aquarium {
            Some(aquarium) => {
                let aquarium_builder = AquariumBuilder::from(&aquarium);
                return render_view(aquarium_builder);
            }
            None => {
                return render_error();
            }

        }
    }
}

    

fn render_view(aquarium_builder: AquariumBuilder) -> Element {

    let mut volume_error = use_signal(|| "");
    let mut floor_height_error = use_signal(|| "");
    let mut name_error = use_signal(|| "");

    let mut aquarium_builder_signal = use_signal(|| aquarium_builder.clone());
    let mut input_volume = use_signal(|| aquarium_builder.volume_liters.clone().map(|v| v.to_string()).unwrap_or("".to_string()));
    let mut input_floor_height = use_signal(|| aquarium_builder.floor_height_cm.map(|v| v.to_string()).unwrap_or("".to_string()));
    let mut input_name = use_signal(|| aquarium_builder.name.clone());

    let mut name_valid = use_signal(|| false);
    let mut name = use_signal(|| "".to_string());

    let initial_name = aquarium_builder.name.clone();
    let name_input = use_signal(|| initial_name);
    let new_name: Signal<Option<String>> = use_signal(|| None);
    let mut custom_name_error = use_signal(|| "".to_string());

    let router = router();

    let mut validate_input = move || {
        let mut valid = true;
        let mut aquarium = aquarium_builder_signal();
        // Name
        match new_name() {
            Some(name) => {
                if !is_aquarium_name_unique(&name) {
                    custom_name_error.set("An aquarium with this name already exists".to_string());
                    valid = false;
                }
                else {
                    aquarium.name(name);
                }
            }
            None => {
                valid = false;
            }
        };

        let parsed_volume = input_volume().parse::<f32>();
        match parsed_volume {
            Ok(volume) => {
                aquarium.volume_liters(volume);
                volume_error.set("")
            }
            Err(error) => {
                volume_error.set("Volume must be a floating point number");
                valid = false;
            }
        }
        // Floor height
        let floor_height = input_floor_height();
        if floor_height.is_empty() {
            aquarium.floor_height_cm(None);
            floor_height_error.set("");
        }
        else {
            let parsed_value = floor_height.parse::<f32>();
            match parsed_value {
                Ok(value) => {
                    aquarium.floor_height_cm(Some(value));
                    floor_height_error.set("")
                }
                Err(error) => {
                    floor_height_error.set("Floor height must be a floating point number");
                    valid = false;
                }
            }
        }

        aquarium_builder_signal.set(aquarium);
        return valid;
    };

    let on_save_aquarium_click = move |_| {
        if(validate_input()) {
            save_aquarium(&aquarium_builder_signal().build());
            router.push(Route::AquariumsView);
        }
    };

    rsx! {
        div {
            id: "edit-aquarium-view-container", 

            div {
                id: "edit-aquarium-form",

                ValidatedTextInput {label: t!("EditAquarium_Name"), input_value: input_name, valid_value: new_name, custom_error: custom_name_error}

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
                        let input_value = event.value();
                        input_volume.set(input_value);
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
                        let input_value = event.value();
                        input_floor_height.set(input_value);
                    },
                }

                if !floor_height_error().is_empty() {
                    div {
                        class: "input-validation-error",
                        "{floor_height_error()}"
                    }
                }

                button {
                    class: "button primary-button",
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
