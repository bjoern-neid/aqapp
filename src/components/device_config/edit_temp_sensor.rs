//! This module contains the edit DS18B20 master view component and helper functions needed by the view.

use super::ADD_DEVICE_PATH;
use crate::backend::persistency::device_config::{
    get_device_config, get_device_configs_from_context, get_ds18b20_master, replace_ds18b20_master,
    DS18B20Builder,
};
use crate::backend::persistency::initialization::is_storage_loaded;
use crate::components::error_handling::{render_error, render_error_view, render_load_screen};
use crate::components::{
    DeviceBaseAttributesInput, DeviceBaseAttributesInputParameters, DeviceNotificationSettings,
    NotificationSettings, PinType,
};
use crate::Route;
use dioxus::prelude::*;
use rust_i18n::t;

/// Renders a view containing input fields to edit a [DS18B20Master].
/// * `esp_id` The id of the [Esp] the device belongs to.
/// * `temp_sensor_id` The id of the [DS18B20Master] to be edited. To add a new sensor, [ADD_DEVICE_PATH] shall be passed.
#[component]
pub fn EditTempSensorView(esp_id: String, temp_sensor_id: String) -> Element {
    if !is_storage_loaded() {
        return render_load_screen();
    }
    let saved_configs = get_device_configs_from_context();
    match get_device_config(&esp_id, &saved_configs) {
        Some(devices) => {
            if temp_sensor_id == ADD_DEVICE_PATH {
                return render_view(esp_id, temp_sensor_id, DS18B20Builder::new());
            }
            match get_ds18b20_master(&temp_sensor_id, &devices) {
                Some(sensor) => {
                    return render_view(esp_id, temp_sensor_id, DS18B20Builder::from(&sensor));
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
    temperature_sensor_id: String,
    temperature_sensor_builder: DS18B20Builder,
) -> Element {
    let sensor_id_u16 = temperature_sensor_id.parse::<u16>().ok();
    let router = router();
    let mut saved_configs = get_device_configs_from_context();

    let sensor_builder_signal = use_signal(|| temperature_sensor_builder);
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
        let sensor = builder.build();

        replace_ds18b20_master(&esp_id, sensor, sensor_id_u16, &mut saved_configs);
        router.push(Route::DeviceConfigView {
            esp_id: { esp_id.clone() },
        });
    };

    rsx! {
        div { class: "view-container",

            form { class: "view-content form-content", onsubmit: save,
                label { class: "view-heading-label",
                    {t!("EditDs18b20Master_DS18B20MasterConfiguration")}
                }

                {render_error(custom_error())}

                DeviceBaseAttributesInput { parameters: base_attributes_input_params }
                NotificationSettings { notification_settings }

                button {
                    r#type: "submit",
                    class: "button primary-button",
                    "data-testid": "button-save-ds18b20-master",
                    {t!("EditDevice_Save")}
                }
            }
        }
    }
}
