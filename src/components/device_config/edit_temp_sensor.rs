use super::ADD_DEVICE_PATH;
use crate::backend::calculations::aquarium::dimensions_cm_to_liters;
use crate::backend::communication::connection::get_esp_status;
use crate::backend::persistency::aquarium::*;
use crate::backend::persistency::device_config::{
    get_device_config, get_device_configs_from_context, save_device_config, DS18B20Builder,
    SimplePumpBuilder,
};
use crate::backend::persistency::esp::{
    get_aquarium_mapped_to_esp, get_esp, save_esp, Esp, EspBuilder, EspStatus,
};
use crate::components::error_handling::{
    render_error, render_error_view, render_errors, render_load_screen,
};
use crate::components::input_validation::render_esp_status;
use crate::components::persistency::AquariumSelect;
use crate::components::util::input_validation::{
    retrieve_validation_messages, ValidatedNumberInput, ValidatedNumberInputParameters,
    ValidatedTextInput, ValidatedTextInputParameters,
};
use crate::components::{DeviceBaseAttributesInput, DeviceBaseAttributesInputParameters, PinType};
use crate::Route;
use aqlib::schemas::devices::ds18b20::DS18B20Master;
use aqlib::schemas::devices::simple_pump::SimplePump;
use aqlib::schemas::devices::Devices;
use dioxus::prelude::*;
use rust_i18n::t;
use std::net::Ipv4Addr;
use validator::ValidateArgs;

#[component]
pub fn EditTempSensorView(esp_id: String, temp_sensor_id: String) -> Element {
    if !is_storage_loaded() {
        return render_load_screen();
    }
    let mut saved_configs = get_device_configs_from_context();
    match get_device_config(&esp_id, &saved_configs) {
        Some(devices) => {
            if temp_sensor_id == ADD_DEVICE_PATH {
                return render_view(esp_id, temp_sensor_id, DS18B20Builder::new(), devices);
            }
            match get_temp_sensor(&temp_sensor_id, &devices) {
                Some(sensor) => {
                    return render_view(
                        esp_id,
                        temp_sensor_id,
                        DS18B20Builder::from(&sensor),
                        devices,
                    );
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
    mut device_config: Devices,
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
        let sensor = builder.build();
        if let Some(original_sensor_id) = sensor_id_u16 {
            let old_sensor_index = device_config
                .ds18b20
                .iter()
                .position(|sensor| sensor.id == original_sensor_id);
            if let Some(idx) = old_sensor_index {
                device_config.ds18b20.remove(idx);
            }
        }

        device_config.ds18b20.push(sensor);
        save_device_config(&esp_id, &device_config, &mut saved_configs);
        router.push(Route::DeviceConfigView {
            esp_id: { esp_id.clone() },
        });
    };

    rsx! {
        div { class: "view-container",

            form { class: "view-content form-content", onsubmit: save,

                {render_error(custom_error())}

                DeviceBaseAttributesInput { parameters: base_attributes_input_params }

                button { r#type: "submit", class: "button primary-button", {t!("EditDevice_Save")} }
            }
        }
    }
}

fn get_temp_sensor(temp_sensor_id: &str, device_config: &Devices) -> Option<DS18B20Master> {
    let sensor_id_u16 = temp_sensor_id.parse::<u16>().ok()?;
    device_config
        .ds18b20
        .iter()
        .find(|sensor| sensor.id == sensor_id_u16)
        .cloned()
}
