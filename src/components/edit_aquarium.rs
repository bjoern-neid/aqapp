use std::ops::Deref;

use dioxus::prelude::*;
use rust_i18n::t;
use validator::ValidateArgs;
use crate::bf::calculations::aquarium::dimensions_cm_to_liters;
use crate::bf::persistency::aquarium::*;
use crate::components::util::input_validation::{ValidatedFloatInput, ValidatedFloatInputParameters, ValidatedTextInput, ValidatedTextInputParameters};
use crate::dioxus_elements::textarea::required;
use crate::Route;

rust_i18n::i18n!("locales");

pub const ADD_AQUARIUM_PATH: &str = "add";

#[component]
pub fn EditAquariumView(id: String) -> Element {

    if id.eq(ADD_AQUARIUM_PATH) {
        return render_view(Aquarium::new());
    }
    else {
        let aquarium = get_aquarium(&id);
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

    let mut name_valid = use_signal(|| false);
    let mut name = use_signal(|| "".to_string());

    let initial_name = aquarium_builder.name.clone();
    let new_name: Signal<Option<String>> = use_signal(|| Some(aquarium_builder.name));
    let mut custom_name_error = use_signal(|| "".to_string());

    let mut new_volume: Signal<Option<f32>> = use_signal(|| aquarium_builder.volume_liters);
    let mut custom_volume_error = use_signal(|| "".to_string());

    let name_input_params = ValidatedTextInputParameters::new(t!("EditAquarium_Name").to_string(), new_name)
        .min_length(AQUARIUM_NAME_MIN_LENGTH)
        .max_length(AQUARIUM_NAME_MAX_LENGTH)
        .clone();

    let mut volume_input_params = ValidatedFloatInputParameters::new(t!("EditAquarium_VolumeLiters").to_string(), new_volume)
        .min(AQUARIUM_VOLUME_MIN)
        .clone();

    let new_floor_height = use_signal(|| aquarium_builder.floor_height_cm);
    let mut floor_height_input_params = ValidatedFloatInputParameters::new(t!("EditAquarium_FloorHeight").to_string(), new_floor_height)
        .required(false)
        .min(AQUARIUM_FLOOR_HEIGHT_MIN)
        .clone();

    let mut enter_volume_as_dimensions = use_signal(|| false);
    let mut length: Signal<Option<f32>> = use_signal(|| None);
    let mut width: Signal<Option<f32>> = use_signal(|| None);
    let mut height: Signal<Option<f32>> = use_signal(|| None);
    let mut length_input_params = ValidatedFloatInputParameters::new(t!("EditAquarium_Length").to_string(), length)
    .min(0.0)
    .clone();
    let mut width_input_params = ValidatedFloatInputParameters::new(t!("EditAquarium_Width").to_string(), width)
        .min(0.0)
        .clone();
    let mut height_input_params = ValidatedFloatInputParameters::new(t!("EditAquarium_Height").to_string(), height)
        .min(0.0)
        .clone();

    let min_temp: Signal<Option<f32>> = use_signal(|| aquarium_builder.min_temp_c);
    let mut min_temp_input_params = ValidatedFloatInputParameters::new(t!("EditAquarium_MinTemperature").to_string(), min_temp)
    .min(AQUARIUM_TEMP_MIN)
    .step(AQUARIUM_TEMP_STEP.to_string())
    .clone();

    let max_temp: Signal<Option<f32>> = use_signal(|| aquarium_builder.max_temp_c);
    let mut max_temp_input_params = ValidatedFloatInputParameters::new(t!("EditAquarium_MaxTemperature").to_string(), max_temp)
    .min(AQUARIUM_TEMP_MIN)
    .step(AQUARIUM_TEMP_STEP.to_string())
    .clone();

    let mut custom_errors: Signal<Vec<String>> = use_signal(|| Vec::new());


    let router = router();

    let mut validate_input = move || {
        let mut valid = true;
        let mut errors: Vec<String> = Vec::new();
        let mut aquarium_builder = aquarium_builder_signal();

        aquarium_builder.name(new_name().unwrap());
        match enter_volume_as_dimensions() {
            true => aquarium_builder.volume_liters(dimensions_cm_to_liters(length().unwrap(), width().unwrap(), height().unwrap())),
            false => aquarium_builder.volume_liters(new_volume().unwrap())
        };

        aquarium_builder.floor_height_cm(new_floor_height());

        aquarium_builder.min_temp_c(min_temp().unwrap());
        aquarium_builder.max_temp_c(max_temp().unwrap());

        let aquarium = aquarium_builder.build();
        match aquarium.validate_with_args(&aquarium) {
            Ok(aq) => {
                aquarium_builder_signal.set(aquarium_builder);
                return true
            },
            Err(err) => {
                dioxus::logger::tracing::info!("errors: {:?}", err);
                err.field_errors()
                .values()
                .flat_map(|vec| vec.iter())
                .map(|error| error.message.clone())
                .filter(|opt| opt.is_some())
                .map(|opt| opt.unwrap())
                .for_each(|msg| errors.push(msg.to_string()));
                custom_errors.set(errors);
                return false;
            }
        }
    };

    rsx! {
        div {
            id: "edit-aquarium-view-container", 
            
            form {
                id: "edit-aquarium-form",
                onsubmit: move |event| {
                    dioxus::logger::tracing::info!("onsubmit: {:?}", event);
                    if(validate_input()) {
                        save_aquarium(&aquarium_builder_signal().build());
                        router.push(Route::AquariumsView);
                    }
                },

                for error in custom_errors().into_iter() {
                    div {
                        class: "error-msg",
                        {error}
                    }
                }

                ValidatedTextInput {parameters: name_input_params}
                
                if enter_volume_as_dimensions() {
                    ValidatedFloatInput {parameters: length_input_params}
                    ValidatedFloatInput {parameters: width_input_params}
                    ValidatedFloatInput {parameters: height_input_params}
                }
                else {
                    ValidatedFloatInput {parameters: volume_input_params}
                }

                div {
                    label {
                        for: "enter-as-dimensions-checkbox",
                        {t!("EditAquarium_EnterVolumeAsDimensions")}
                    }
                    input {
                        id: "enter-as-dimensions-checkbox",
                        r#type: "checkbox",
                        value: enter_volume_as_dimensions(),
                        onchange: move |event| {
                            let checked = event.parsed::<bool>().ok().unwrap();
                            enter_volume_as_dimensions.set(checked);
                        },
                    }
                }

                ValidatedFloatInput {parameters: floor_height_input_params}

                ValidatedFloatInput {parameters: min_temp_input_params}

                ValidatedFloatInput {parameters: max_temp_input_params}

                button {
                    r#type: "submit",
                    class: "button primary-button",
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
