//! This module contains the edit simple sensor view component and helper functions needed by the view.

use super::ADD_DEVICE_PATH;
use crate::backend::persistency::device_config::{
    get_device_config, get_device_configs_from_context, save_device_config, SimpleSensorBuilder,
};
use crate::backend::persistency::initialization::is_storage_loaded;
use crate::components::error_handling::{render_error, render_error_view, render_load_screen};
use crate::components::{
    DeviceBaseAttributesInput, DeviceBaseAttributesInputParameters, DeviceNotificationSettings,
    NotificationSettings, PinType,
};
use crate::Route;
use aqlib::schemas::devices::simple_sensor::SimpleSensor;
use aqlib::schemas::devices::Devices;
use dioxus::prelude::*;
use rust_i18n::t;

/// Renders a view containing input fields to edit a [SimpleSensor].
/// * `esp_id` The id of the [Esp] the sensor belongs to.
/// * `simple_sensor_id` The id of the sensor to be edited. To add a new sensor, [ADD_DEVICE_PATH] shall be passed.
#[component]
pub fn EditSimpleSensorView(esp_id: String, simple_sensor_id: String) -> Element {
    let saved_configs = get_device_configs_from_context();
    if !is_storage_loaded() {
        return render_load_screen();
    }
    match get_device_config(&esp_id, &saved_configs) {
        Some(devices) => {
            if simple_sensor_id == ADD_DEVICE_PATH {
                return render_view(
                    esp_id,
                    simple_sensor_id,
                    SimpleSensorBuilder::new(),
                    devices,
                );
            }
            match get_simple_sensor(&simple_sensor_id, &devices) {
                Some(simple_sensor) => {
                    return render_view(
                        esp_id,
                        simple_sensor_id,
                        SimpleSensorBuilder::from(&simple_sensor),
                        devices,
                    );
                }
                None => {
                    let error_msg = t!(
                        "EditEspDevice_NoDeviceWithIdExistsForEspWithId",
                        device_type = t!("EditEspDevice_SimpleSensor"),
                        device_id = simple_sensor_id,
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
    simple_sensor_id: String,
    simple_sensor_builder: SimpleSensorBuilder,
    mut device_config: Devices,
) -> Element {
    let sensor_id_u16 = simple_sensor_id.parse::<u16>().ok();
    let router = router();
    let mut saved_configs = get_device_configs_from_context();

    let sensor_builder_signal = use_signal(|| simple_sensor_builder);

    let mut custom_error: Signal<Option<String>> = use_signal(|| None);

    let base_attributes_input_params = DeviceBaseAttributesInputParameters::new(
        sensor_builder_signal().id,
        sensor_builder_signal().name,
        sensor_builder_signal().pin_num,
        PinType::InputOutput,
        None,
        None,
        Vec::new(),
        esp_id.clone(),
    );

    let notification_settings = DeviceNotificationSettings::new(
        esp_id.clone(),
        sensor_builder_signal().preferred_notification_target_ids,
        sensor_builder_signal().suppress_notifications,
    );

    let save = move |_| {
        if let Some(error) = (base_attributes_input_params.error)() {
            custom_error.set(Some(error));
            return;
        }

        let mut builder = sensor_builder_signal();
        builder.id((base_attributes_input_params.id_and_name.id)().unwrap_or_default());
        if let Some(name) = (base_attributes_input_params.id_and_name.name)() {
            builder.name(name);
        }
        builder.pin_num((base_attributes_input_params.pin_parameters.pin_num)());
        builder.preferred_notification_target_ids(
            (notification_settings.preferred_notification_targets)()
        );
        builder.suppress_notifications((notification_settings.suppress_notifications)());

        let simple_sensor = builder.build();
        if let Some(original_sensor_id) = sensor_id_u16 {
            let old_sensor_index = device_config
                .simple_sensors
                .iter()
                .position(|sensor| sensor.id == original_sensor_id);
            if let Some(idx) = old_sensor_index {
                device_config.simple_sensors.remove(idx);
            }
        }

        device_config.simple_sensors.push(simple_sensor);
        save_device_config(&esp_id, &device_config, &mut saved_configs);
        router.push(Route::DeviceConfigView {
            esp_id: { esp_id.clone() },
        });
    };

    rsx! {
        div { class: "view-container",

            form { class: "view-content form-content", onsubmit: save,
                label { class: "view-heading-label", {t!("EditSimpleSensor_SimpleSensorConfiguration")} }

                {render_error(custom_error())}

                DeviceBaseAttributesInput { parameters: base_attributes_input_params }
                NotificationSettings { notification_settings }

                button {
                    r#type: "submit",
                    class: "button primary-button",
                    "data-testid": "button-save-simple-sensor",
                    {t!("EditDevice_Save")}
                }
            }
        }
    }
}

fn get_simple_sensor(simple_sensor_id: &str, device_config: &Devices) -> Option<SimpleSensor> {
    let sensor_id_u16 = simple_sensor_id.parse::<u16>().ok()?;
    device_config
        .simple_sensors
        .iter()
        .find(|sensor| sensor.id == sensor_id_u16)
        .cloned()
}
