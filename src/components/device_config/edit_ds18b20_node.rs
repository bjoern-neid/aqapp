//! This module contains the edit DS18B20 node view component and helper functions needed by the view.

use super::ADD_DEVICE_PATH;
use crate::backend::persistency::device_config::{
    get_device_config, get_device_configs_from_context, get_ds18b20_master, remove_ds18b20_node,
    replace_ds18b20_master, DS18B20NodeBuilder,
};
use crate::backend::persistency::error_handling::PersistencyError;
use crate::backend::persistency::initialization::is_storage_loaded;
use crate::components::error_handling::{render_error_view, render_errors, render_load_screen};
use crate::components::input_validation::{
    ValidatedNumberInput, ValidatedNumberInputParameters, ValidatedTextInput,
    ValidatedTextInputParameters,
};
use crate::Route;
use aqlib::schemas::devices::ds18b20::{DS18B20Master, DS18B20Node, MeasureResolution};
use dioxus::prelude::*;
use rust_i18n::t;
use std::str::FromStr;
use strum::IntoEnumIterator;
use strum_macros::EnumIter;

/// Wrapper for [MeasureResolution] which supports iterating over variants and retrieving the resolution in number of decimal places.
#[derive(Debug, EnumIter)]
enum MeasureResolutionDecimalPlaces {
    B9,
    B10,
    B11,
    B12,
}

impl MeasureResolutionDecimalPlaces {
    /// Returns the accuracy in number of decimal places.
    pub fn get_decimal_places(&self) -> u8 {
        match self {
            MeasureResolutionDecimalPlaces::B9 => 1,
            MeasureResolutionDecimalPlaces::B10 => 2,
            MeasureResolutionDecimalPlaces::B11 => 3,
            MeasureResolutionDecimalPlaces::B12 => 4,
        }
    }

    /// Converts to [MeasureResolution].
    pub fn to_measure_resolution(&self) -> MeasureResolution {
        match self {
            MeasureResolutionDecimalPlaces::B9 => MeasureResolution::B9,
            MeasureResolutionDecimalPlaces::B10 => MeasureResolution::B10,
            MeasureResolutionDecimalPlaces::B11 => MeasureResolution::B11,
            MeasureResolutionDecimalPlaces::B12 => MeasureResolution::B12,
        }
    }

    /// Converts from [MeasureResolution].
    pub fn from(measure_resolution: MeasureResolution) -> Self {
        match measure_resolution {
            MeasureResolution::B9 => MeasureResolutionDecimalPlaces::B9,
            MeasureResolution::B10 => MeasureResolutionDecimalPlaces::B10,
            MeasureResolution::B11 => MeasureResolutionDecimalPlaces::B11,
            MeasureResolution::B12 => MeasureResolutionDecimalPlaces::B12,
        }
    }
}

impl FromStr for MeasureResolutionDecimalPlaces {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "1" => Ok(MeasureResolutionDecimalPlaces::B9),
            "2" => Ok(MeasureResolutionDecimalPlaces::B10),
            "3" => Ok(MeasureResolutionDecimalPlaces::B11),
            "4" => Ok(MeasureResolutionDecimalPlaces::B12),
            _ => Err(()),
        }
    }
}

/// Renders a view containing input fields to edit a [DS18B20Node].
/// * `esp_id` The id of the [Esp] the device belongs to.
/// * `temp_sensor_id` The id of the [DS18B20Master] the node belongs to.
/// * `node_name` The name of the [DS18B20Node] to be edited. To add a new node, [ADD_DEVICE_PATH] shall be passed.
#[component]
pub fn EditDS18B20NodeView(esp_id: String, temp_sensor_id: String, node_name: String) -> Element {
    if !is_storage_loaded() {
        return render_load_screen();
    }
    let saved_configs = get_device_configs_from_context();
    match get_device_config(&esp_id, &saved_configs) {
        Some(devices) => match get_ds18b20_master(&temp_sensor_id, &devices) {
            Some(ds18b20_master) => {
                if node_name == ADD_DEVICE_PATH {
                    return render_view(esp_id, temp_sensor_id, DS18B20NodeBuilder::new());
                }
                match get_ds18b20_node(&node_name, &ds18b20_master) {
                    Some(node) => {
                        return render_view(
                            esp_id,
                            temp_sensor_id,
                            DS18B20NodeBuilder::from(&node),
                        );
                    }
                    None => {
                        let error_msg = t!(
                            "EditDs18b20Node_ErrorNodeWithNameDoesNotExist",
                            node_name = node_name
                        )
                        .to_string();
                        return render_error_view(error_msg);
                    }
                }
            }
            None => {
                let error_msg = t!(
                    "EditEspDevice_NoDeviceWithIdExistsForEspWithId",
                    device_type = t!("EditEspDevice_TemperatureSensor"),
                    device_id = temp_sensor_id,
                    esp_id = esp_id
                )
                .to_string();
                return render_error_view(error_msg);
            }
        },
        None => {
            let error_msg =
                t!("EditEspDevice_ErrorNoDeviceConfigForEspFound", id = esp_id).to_string();
            return render_error_view(error_msg);
        }
    }
}

fn render_view(
    esp_id: String,
    temperature_sensor_id: String,
    node_builder: DS18B20NodeBuilder,
) -> Element {
    let original_node_name = use_signal(|| node_builder.name.clone());

    let new_name = use_signal(|| node_builder.name.clone());
    let new_rom_code = use_signal(|| node_builder.rom_code);
    let new_measure_resolution = use_signal(|| node_builder.measure_resolution.clone());
    let builder_signal = use_signal(|| node_builder);

    let name_input_params =
        ValidatedTextInputParameters::new(t!("EditDs18b20Node_Name").to_string(), new_name)
            .data_testid("input-ds18b20-node-name")
            .clone();
    let rom_code_input_params = ValidatedNumberInputParameters::new(
        t!("EditDs18b20Node_RomCode").to_string(),
        new_rom_code,
    )
    .data_testid("input-ds18b20-node-rom-code")
    .clone();

    let router = router();
    let mut custom_errors: Signal<Vec<String>> = use_signal(Vec::new);

    let mut saved_configs = get_device_configs_from_context();
    let device_config = get_device_config(&esp_id, &saved_configs)
        .ok_or(PersistencyError::GenericPersistencyError)?;
    let ds18b20_master = get_ds18b20_master(&temperature_sensor_id, &device_config)
        .ok_or(PersistencyError::GenericPersistencyError)?;
    let mut ds18b20_master_signal = use_signal(|| ds18b20_master);

    let mut validate = move || {
        let mut errors: Vec<String> = Vec::new();
        if original_node_name() != new_name() {
            let existing_node_names: Vec<String> = ds18b20_master_signal()
                .nodes
                .into_iter()
                .map(|node| node.name)
                .collect();
            if existing_node_names.contains(&new_name().unwrap()) {
                errors.push(t!("EditDs18b20Node_ErrorNameAlreadyExists").to_string())
            }
        }
        custom_errors.set(errors.clone());
        errors.is_empty()
    };

    let save = move |_| {
        if !validate() {
            return;
        }

        let mut builder = builder_signal();
        builder.name(new_name().unwrap_or_default());
        builder.rom_code(new_rom_code().unwrap_or_default());
        builder.measure_resolution(new_measure_resolution());
        let node = builder.build();

        if let Some(name) = original_node_name() {
            let updated_master =
                remove_ds18b20_node(&esp_id, ds18b20_master_signal(), name, &mut saved_configs);
            ds18b20_master_signal.set(updated_master);
        }

        let mut master = ds18b20_master_signal();
        master.nodes.push(node);
        replace_ds18b20_master(&esp_id, master.clone(), Some(master.id), &mut saved_configs);

        router.push(Route::DS18B20NodesView {
            esp_id: esp_id.clone(),
            temp_sensor_id: temperature_sensor_id.clone(),
        });
    };

    rsx! {
        div { class: "view-container",

            form { class: "view-content form-content", onsubmit: save,
                label { class: "view-heading-label", {t!("EditDs18b20Node_DS18B20NodeConfiguration")} }

                {render_errors(custom_errors())}

                ValidatedTextInput { parameters: name_input_params }
                ValidatedNumberInput { parameters: rom_code_input_params }
                MeasureResolutionSelect { measure_resolution_signal: new_measure_resolution }

                button {
                    r#type: "submit",
                    class: "button primary-button",
                    "data-testid": "button-save-ds18b20-node",
                    {t!("EditDevice_Save")}
                }
            }
        }
    }
}

#[component]
fn MeasureResolutionSelect(measure_resolution_signal: Signal<MeasureResolution>) -> Element {
    rsx! {
        label { class: "input-label", {t!("EditDs18b20Node_MeasureResolution")} }
        select {
            onchange: move |event| {
                match event.parsed::<MeasureResolutionDecimalPlaces>() {
                    Ok(measure_resolution) => {
                        measure_resolution_signal
                            .set(measure_resolution.to_measure_resolution());
                    }
                    Err(_) => measure_resolution_signal.set(MeasureResolution::default()),
                }
            },
            "data-testid": "select-ds18b20-node-measure-resolution",
            {
                MeasureResolutionDecimalPlaces::iter()
                    .map(|res| {
                        let decimal_places = res.get_decimal_places();
                        let decimal_places_text = t!("EditDs18b20Node_DecimalPlaces");
                        let option_label = format!("{} {}", decimal_places, decimal_places_text);
                        let initially_selected = MeasureResolutionDecimalPlaces::from(
                                measure_resolution_signal(),
                            )
                            .get_decimal_places();
                        rsx! {
                            option {
                                key: "{decimal_places}",
                                value: "{decimal_places}",
                                initial_selected: "{initially_selected == decimal_places}",
                                "{option_label}"
                            }
                        }
                    })
            }
        }
    }
}

/// Returns the [DS18B20Node] with the given `node_name` from the `ds18b20_master` if present.
fn get_ds18b20_node(node_name: &str, ds18b20_master: &DS18B20Master) -> Option<DS18B20Node> {
    ds18b20_master
        .nodes
        .iter()
        .find(|node| node.name == node_name)
        .cloned()
}
