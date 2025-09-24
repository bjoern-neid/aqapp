//! This module contains the edit TDS sensor view component and helper functions needed by the view.

use super::ADD_DEVICE_PATH;
use crate::backend::persistency::device_config::{
    get_device_config, get_device_configs_from_context, save_device_config, TDSSensorBuilder,
};
use crate::backend::persistency::initialization::is_storage_loaded;
use crate::components::commons::{Checkbox, CheckboxWithTestId};
use crate::components::error_handling::{render_error_view, render_errors, render_load_screen};
use crate::components::input_validation::{ValidatedNumberInput, ValidatedNumberInputParameters};
use crate::components::{
    DS18B20NodeSelect, DeviceBaseAttributesInput, DeviceBaseAttributesInputParameters,
    DeviceNotificationSettings, DeviceType, NotificationSettings, PinType, TargetDeviceSelect,
};
use crate::Route;
use aqlib::schemas::devices::tds_sensor::{Attenuation, Calibration, Resolution, TDSSensor};
use aqlib::schemas::devices::Devices;
use dioxus::prelude::*;
use rust_i18n::t;
use strum::IntoEnumIterator;

const CALIBRATION_VALUE_MIN: f32 = 0.01;

/// Renders a view containing input fields to edit a [SimpleSensor].
/// * `esp_id` The id of the [Esp] the sensor belongs to.
/// * `simple_sensor_id` The id of the sensor to be edited. To add a new sensor, [ADD_DEVICE_PATH] shall be passed.
#[component]
pub fn EditTdsSensorView(esp_id: String, tds_sensor_id: String) -> Element {
    let saved_configs = get_device_configs_from_context();
    if !is_storage_loaded() {
        return render_load_screen();
    }
    match get_device_config(&esp_id, &saved_configs) {
        Some(devices) => {
            if tds_sensor_id == ADD_DEVICE_PATH {
                return render_view(esp_id, tds_sensor_id, TDSSensorBuilder::new(), devices);
            }
            match get_tds_sensor(&tds_sensor_id, &devices) {
                Some(tds_sensor) => {
                    return render_view(
                        esp_id,
                        tds_sensor_id,
                        TDSSensorBuilder::from(&tds_sensor),
                        devices,
                    );
                }
                None => {
                    let error_msg = t!(
                        "EditEspDevice_NoDeviceWithIdExistsForEspWithId",
                        device_type = t!("EditEspDevice_TdsSensor"),
                        device_id = tds_sensor_id,
                        esp_id = esp_id
                    )
                    .to_string();
                    return render_error_view(error_msg);
                }
            }
        }
        None => {
            let error_msg =
                t!("EditEspDevice_ErrorNoDeviceConfigForEspFound", id = esp_id).to_string();
            return render_error_view(error_msg);
        }
    }
}

fn render_view(
    esp_id: String,
    tds_sensor_id: String,
    tds_sensor_builder: TDSSensorBuilder,
    mut device_config: Devices,
) -> Element {
    let sensor_id_u16 = tds_sensor_id.parse::<u16>().ok();
    let router = router();
    let mut saved_configs = get_device_configs_from_context();

    let mut custom_errors: Signal<Vec<String>> = use_signal(Vec::new);
    let use_static_temperature = use_signal(|| tds_sensor_builder.static_temperature.is_some());
    let mut builder_signal = use_signal(|| tds_sensor_builder.clone());

    let base_attributes_input_params = DeviceBaseAttributesInputParameters::new(
        tds_sensor_builder.id,
        tds_sensor_builder.name,
        tds_sensor_builder.pin_num,
        PinType::InputOutput,
        None,
        None,
        Vec::new(),
        esp_id.clone(),
    );
    let new_attenuation = use_signal(|| tds_sensor_builder.attenuation.clone());
    let new_resolution = use_signal(|| tds_sensor_builder.resolution.clone());
    let new_temperature_sensor_id = use_signal(|| tds_sensor_builder.temperature_sensor_id);
    let new_temperature_sensor_node_name =
        use_signal(|| tds_sensor_builder.temperature_sensor_node_name);
    let new_static_temperature = use_signal(|| tds_sensor_builder.static_temperature);
    let static_temperature_input_params = ValidatedNumberInputParameters::new(
        t!("EditTdsSensor_StaticTemperatureDegreesCelsius").to_string(),
        new_static_temperature,
    )
    .data_testid("input-tds-sensor-static-temperature")
    .clone();

    let new_adc_calibration = use_signal(|| tds_sensor_builder.calibration);
    let new_calibration_value = use_signal(|| tds_sensor_builder.calibration_value);
    let calibration_value_input_params = ValidatedNumberInputParameters::new(
        t!("EditTdsSensor_CalibrationValue").to_string(),
        new_calibration_value,
    )
    .required(false)
    .min(CALIBRATION_VALUE_MIN)
    .data_testid("input-tds-sensor-calibration-value")
    .clone();

    let notification_settings = DeviceNotificationSettings::new(
        esp_id.clone(),
        tds_sensor_builder.preferred_notification_target_ids,
        tds_sensor_builder.suppress_notifications,
    );

    let mut validate = move || {
        let mut errors: Vec<String> = Vec::new();
        if let Some(error) = (base_attributes_input_params.error)() {
            errors.push(error);
        }

        let mut builder = TDSSensorBuilder::new();
        builder.id((base_attributes_input_params.id_and_name.id)().unwrap_or_default());
        if let Some(name) = (base_attributes_input_params.id_and_name.name)() {
            builder.name(name);
        }
        if let Some(pin_num) = (base_attributes_input_params.pin_parameters.pin_num)() {
            builder.pin_num(pin_num);
        }
        builder.attenuation = new_attenuation();
        builder.resolution = new_resolution();
        if use_static_temperature() {
            builder.static_temperature = new_static_temperature();
        } else {
            if new_temperature_sensor_id().is_none() {
                errors.push(
                    t!(
                        "Validation_ErrorOptionMustBeSome",
                        label = t!("EditTdsSensor_TemperatureSensor")
                    )
                    .to_string(),
                );
            }
            if new_temperature_sensor_node_name().is_none() {
                errors.push(
                    t!(
                        "Validation_ErrorOptionMustBeSome",
                        label = t!("EditRoutine_DS18B20Node")
                    )
                    .to_string(),
                );
            }
            builder.temperature_sensor_id = new_temperature_sensor_id();
            builder.temperature_sensor_node_name = new_temperature_sensor_node_name();
        }
        builder.calibration = new_adc_calibration();
        builder.calibration_value = new_calibration_value();
        builder.preferred_notification_target_ids(
            (notification_settings.preferred_notification_targets)()
        );
        builder.suppress_notifications((notification_settings.suppress_notifications)());

        custom_errors.set(errors.clone());
        builder_signal.set(builder);
    };

    let save = {
        let esp_id_clone = esp_id.clone();
        move |_| {
            validate();
            if !custom_errors.is_empty() {
                return;
            }

            let tds_sensor = builder_signal().build();
            if let Some(original_sensor_id) = sensor_id_u16 {
                let old_sensor_index = device_config
                    .tds_sensors
                    .iter()
                    .position(|sensor| sensor.id == original_sensor_id);
                if let Some(idx) = old_sensor_index {
                    device_config.tds_sensors.remove(idx);
                }
            }

            device_config.tds_sensors.push(tds_sensor);
            save_device_config(&esp_id_clone.clone(), &device_config, &mut saved_configs);
            router.push(Route::DeviceConfigView {
                esp_id: { esp_id_clone.clone() },
            });
        }
    };

    rsx! {
        div { class: "view-container",

            form { class: "view-content form-content", onsubmit: save,
                label { class: "view-heading-label", {t!("EditTdsSensor_TdsSensorConfiguration")} }

                {render_errors(custom_errors())}

                DeviceBaseAttributesInput { parameters: base_attributes_input_params }
                AttenuationSelect { attenuation_signal: new_attenuation }
                ResolutionSelect { resolution_signal: new_resolution }

                if use_static_temperature() {
                    ValidatedNumberInput { parameters: static_temperature_input_params }
                } else {
                    TargetDeviceSelect {
                        esp_id: esp_id.clone(),
                        device_type: DeviceType::DS18B20Master,
                        selected_device_id: new_temperature_sensor_id,
                        errors_signal: custom_errors,
                        label: t!("EditTdsSensor_TemperatureSensor").to_string(),
                    }
                    DS18B20NodeSelect {
                        esp_id,
                        device_id: new_temperature_sensor_id(),
                        selected_node: new_temperature_sensor_node_name,
                    }
                }
                CheckboxWithTestId {
                    checked: use_static_temperature,
                    label: t!("EditTdsSensor_UseStaticTemperature").to_string(),
                    test_id: "checkbox-tds-sensor-use-static-temperature",
                }

                CalibrationSelect { calibration_signal: new_adc_calibration }
                ValidatedNumberInput { parameters: calibration_value_input_params }

                NotificationSettings { notification_settings }

                button {
                    r#type: "submit",
                    class: "button primary-button",
                    "data-testid": "button-save-tds-sensor",
                    {t!("EditDevice_Save")}
                }
            }
        }
    }
}

fn get_tds_sensor(tds_sensor_id: &str, device_config: &Devices) -> Option<TDSSensor> {
    let sensor_id_u16 = tds_sensor_id.parse::<u16>().ok()?;
    device_config
        .tds_sensors
        .iter()
        .find(|sensor| sensor.id == sensor_id_u16)
        .cloned()
}

#[component]
fn AttenuationSelect(attenuation_signal: Signal<Attenuation>) -> Element {
    let initially_selected = attenuation_signal();
    rsx! {
        label { class: "input-label", {t!("EditTdsSensor_Attenuation")} }
        select {
            onchange: move |event| {
                match event.parsed::<Attenuation>() {
                    Ok(attenuation) => {
                        attenuation_signal.set(attenuation);
                    }
                    Err(_) => attenuation_signal.set(Attenuation::default()),
                }
            },
            "data-testid": "select-tds-sensor-attenuation",
            {
                Attenuation::iter()
                    .map(|attenuation| {
                        let label = attenuation.to_string();
                        rsx! {
                            option {
                                key: "{attenuation}",
                                value: "{attenuation}",
                                initial_selected: "{initially_selected == attenuation}",
                                "{label}"
                            }
                        }
                    })
            }
        }
    }
}

#[component]
fn ResolutionSelect(resolution_signal: Signal<Resolution>) -> Element {
    let initially_selected = resolution_signal();
    rsx! {
        label { class: "input-label", {t!("EditTdsSensor_Resolution")} }
        select {
            onchange: move |event| {
                match event.parsed::<Resolution>() {
                    Ok(resolution) => {
                        resolution_signal.set(resolution);
                    }
                    Err(_) => resolution_signal.set(Resolution::default()),
                }
            },
            "data-testid": "select-tds-sensor-resolution",
            {
                Resolution::iter()
                    .map(|resolution| {
                        let label = resolution.to_string();
                        rsx! {
                            option {
                                key: "{resolution}",
                                value: "{resolution}",
                                initial_selected: "{initially_selected == resolution}",
                                "{label}"
                            }
                        }
                    })
            }
        }
    }
}

#[component]
fn CalibrationSelect(calibration_signal: Signal<Calibration>) -> Element {
    let initially_selected = calibration_signal();
    rsx! {
        label { class: "input-label", {t!("EditTdsSensor_AdcCalibration")} }
        select {
            onchange: move |event| {
                match event.parsed::<Calibration>() {
                    Ok(calibration) => {
                        calibration_signal.set(calibration);
                    }
                    Err(_) => calibration_signal.set(Calibration::default()),
                }
            },
            "data-testid": "select-tds-sensor-adc-calibration",
            {
                Calibration::iter()
                    .map(|calibration| {
                        let label = calibration.to_string();
                        rsx! {
                            option {
                                key: "{calibration}",
                                value: "{calibration}",
                                initial_selected: "{initially_selected == calibration}",
                                "{label}"
                            }
                        }
                    })
            }
        }
    }
}
