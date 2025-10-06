//! This module contains the edit aquarium view component and helper functions needed by the view.

use super::util::error_handling::{render_error_view, render_load_screen};
use crate::backend::calculations::aquarium::dimensions_cm_to_liters;
use crate::backend::persistency::aquarium::*;
use crate::backend::persistency::esp::{
    get_esps_from_context, get_esps_not_mapped_to_other_aquariums,
};
use crate::backend::persistency::global_signals::get_info_banner_parameters;
use crate::backend::persistency::initialization::is_storage_loaded;
use crate::components::commons::{Checkbox, CheckboxWithTestId};
use crate::components::error_handling::render_errors;
use crate::components::util::input_validation::{
    retrieve_validation_messages, ValidatedNumberInput, ValidatedNumberInputParameters,
    ValidatedTextInput, ValidatedTextInputParameters,
};
use crate::Route;
use dioxus::prelude::*;
use rust_i18n::t;
use std::collections::BTreeSet;
use validator::ValidateArgs;

pub const ADD_AQUARIUM_PATH: &str = "add";

/// Renders a view containing input fields to edit an [Aquarium].
/// * `id` The id of the [Aquarium] to be edited. If a new [Aquarium] is to be created, [ADD_AQUARIUM_PATH] is to be passed.
#[component]
pub fn EditAquariumView(id: String) -> Element {
    if id.eq(ADD_AQUARIUM_PATH) {
        return render_view(Aquarium::new());
    } else {
        if (!is_storage_loaded()) {
            return render_load_screen();
        }
        let aquarium = get_aquarium(&id);
        match aquarium {
            Some(aquarium) => {
                let aquarium_builder = AquariumBuilder::from(&aquarium);
                return render_view(aquarium_builder);
            }
            None => {
                let error_msg = t!("EditAquarium_ErrorAquariumNotFound", id = id).to_string();
                return render_error_view(error_msg);
            }
        }
    }
}

fn render_view(aquarium_builder: AquariumBuilder) -> Element {
    let esps_signal = get_esps_from_context();
    let mut aquarium_builder_signal = use_signal(|| aquarium_builder.clone());
    let initial_volume = aquarium_builder.volume_liters;
    let initial_min_temp = aquarium_builder.min_temp_c;
    let initial_max_temp = aquarium_builder.max_temp_c;

    let new_name: Signal<Option<String>> = use_signal(|| Some(aquarium_builder.name));
    let name_input_params =
        ValidatedTextInputParameters::new(t!("EditAquarium_Name").to_string(), new_name)
            .min_length(AQUARIUM_NAME_MIN_LENGTH)
            .max_length(AQUARIUM_NAME_MAX_LENGTH)
            .data_testid("input-aquarium-name")
            .clone();

    let new_volume: Signal<Option<f32>> = use_signal(|| aquarium_builder.volume_liters);
    let volume_input_params = ValidatedNumberInputParameters::new(
        t!("EditAquarium_VolumeLiters").to_string(),
        new_volume,
    )
    .min(AQUARIUM_VOLUME_MIN)
    .data_testid("input-aquarium-volume")
    .clone();

    let mut enter_volume_as_dimensions = use_signal(|| false);
    let length: Signal<Option<f32>> = use_signal(|| None);
    let width: Signal<Option<f32>> = use_signal(|| None);
    let height: Signal<Option<f32>> = use_signal(|| None);
    let length_input_params =
        ValidatedNumberInputParameters::new(t!("EditAquarium_Length").to_string(), length)
            .min(0.0)
            .data_testid("input-aquarium-length")
            .clone();
    let width_input_params =
        ValidatedNumberInputParameters::new(t!("EditAquarium_Width").to_string(), width)
            .min(0.0)
            .data_testid("input-aquarium-width")
            .clone();
    let height_input_params =
        ValidatedNumberInputParameters::new(t!("EditAquarium_Height").to_string(), height)
            .min(0.0)
            .data_testid("input-aquarium-height")
            .clone();

    let new_floor_height = use_signal(|| aquarium_builder.floor_height_cm);
    let floor_height_input_params = ValidatedNumberInputParameters::new(
        t!("EditAquarium_FloorHeight").to_string(),
        new_floor_height,
    )
    .required(false)
    .min(AQUARIUM_FLOOR_HEIGHT_MIN)
    .data_testid("input-aquarium-floor-height")
    .clone();

    let min_temp: Signal<Option<f32>> = use_signal(|| aquarium_builder.min_temp_c);
    let min_temp_input_params = ValidatedNumberInputParameters::new(
        t!("EditAquarium_MinTemperature").to_string(),
        min_temp,
    )
    .min(AQUARIUM_TEMP_MIN)
    .step(AQUARIUM_TEMP_STEP.to_string())
    .data_testid("input-aquarium-min-temp")
    .clone();

    let max_temp: Signal<Option<f32>> = use_signal(|| aquarium_builder.max_temp_c);
    let max_temp_input_params = ValidatedNumberInputParameters::new(
        t!("EditAquarium_MaxTemperature").to_string(),
        max_temp,
    )
    .min(AQUARIUM_TEMP_MIN)
    .step(AQUARIUM_TEMP_STEP.to_string())
    .data_testid("input-aquarium-max-temp")
    .clone();

    let mut custom_errors: Signal<Vec<String>> = use_signal(Vec::new);

    let mut selected_esps: Signal<BTreeSet<String>> = use_signal(|| aquarium_builder_signal().esps);

    let router = router();

    let mut validate_input = move || {
        let mut aquarium_builder = aquarium_builder_signal();

        aquarium_builder.name(new_name().unwrap());
        match enter_volume_as_dimensions() {
            true => aquarium_builder.volume_liters(dimensions_cm_to_liters(
                length().unwrap(),
                width().unwrap(),
                height().unwrap(),
            )),
            false => aquarium_builder.volume_liters(new_volume().unwrap()),
        };

        aquarium_builder.floor_height_cm(new_floor_height());

        aquarium_builder.min_temp_c(min_temp().unwrap());
        aquarium_builder.max_temp_c(max_temp().unwrap());

        aquarium_builder.esps(selected_esps());

        let aquarium = aquarium_builder.build();
        match aquarium.validate_with_args(&aquarium) {
            Ok(_aq) => {
                aquarium_builder_signal.set(aquarium_builder);
                return true;
            }
            Err(err) => {
                let error_messages = retrieve_validation_messages(&err);
                custom_errors.set(error_messages);
                return false;
            }
        }
    };

    let show_values_changed_info_banner = move || {
        if initial_volume.is_some() && initial_min_temp.is_some() && initial_max_temp.is_some() {
            let mut relevant_value_changed = false;
            if initial_volume != new_volume() {
                relevant_value_changed = true;
            }
            if initial_min_temp != min_temp() {
                relevant_value_changed = true;
            }
            if initial_max_temp != max_temp() {
                relevant_value_changed = true;
            }
            if relevant_value_changed {
                let mut banner_params = get_info_banner_parameters();
                let mut current_params = banner_params();
                current_params.text =
                    Some(t!("EditAquarium_AquariumAttributesChangedAdaptRoutines").to_string());
                banner_params.set(current_params);
            }
        }
    };

    let esps_rendered =
        get_esps_not_mapped_to_other_aquariums(aquarium_builder_signal().id, esps_signal)
            .into_iter()
            .map(|esp| {
                let checkbox_id = "checkbox-".to_string() + &esp.id;
                let esp_name = esp
                    .name
                    .unwrap_or(t!("EditAquarium_UnnamedEsp").to_string());
                let esp_label = format!("{esp_name} ({esp_ip})", esp_ip = esp.ip);
                rsx! {
                    div {
                        input {
                            id: "{checkbox_id}",
                            r#type: "checkbox",
                            checked: "{selected_esps().contains(&esp.id)}",
                            oninput: move |event| {
                                let checked = event.parsed::<bool>().ok().unwrap();
                                let mut selected_devices = selected_esps();
                                match checked {
                                    true => {
                                        selected_devices.insert(esp.id.clone());
                                    }
                                    false => {
                                        selected_devices.remove(&esp.id);
                                    }
                                }
                                selected_esps.set(selected_devices);
                            },
                        }
                        label { r#for: "{checkbox_id}", {esp_label} }
                    }
                }
            });

    rsx! {
        div { class: "view-container",

            form {
                class: "view-content form-content",
                onsubmit: move |_event| {
                    if validate_input() {
                        save_aquarium(&aquarium_builder_signal().build());
                        dioxus::logger::tracing::info!("{:?}", & aquarium_builder_signal().build());
                        router.push(Route::AquariumsView);
                        show_values_changed_info_banner();
                    }
                },
                label { class: "view-heading-label", {t!("EditAquarium_AquariumConfiguration")} }

                {render_errors(custom_errors())}

                ValidatedTextInput { parameters: name_input_params }

                if enter_volume_as_dimensions() {
                    ValidatedNumberInput { parameters: length_input_params }
                    ValidatedNumberInput { parameters: width_input_params }
                    ValidatedNumberInput { parameters: height_input_params }
                } else {
                    ValidatedNumberInput { parameters: volume_input_params }
                }

                CheckboxWithTestId {
                    checked: enter_volume_as_dimensions,
                    label: t!("EditAquarium_EnterVolumeAsDimensions").to_string(),
                    test_id: "checkbox-aquarium-volume-as-dimensions",
                }

                ValidatedNumberInput { parameters: floor_height_input_params }

                ValidatedNumberInput { parameters: min_temp_input_params }

                ValidatedNumberInput { parameters: max_temp_input_params }

                label { class: "input-label", {t!("EditAquarium_AssignedDevices")} }
                div { {t!("EditAquarium_NoteOnlyUnmappedDevicesShown")} }
                div { class: "checkbox-list", {esps_rendered} }

                button {
                    r#type: "submit",
                    class: "button primary-button",
                    "data-testid": "button-aquarium-save",
                    {t!("EditAquarium_Save")}
                }
            }
        }
    }
}
