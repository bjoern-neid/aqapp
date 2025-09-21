//! This module contains the edit simple pump view component and helper functions needed by the view.

use super::ADD_DEVICE_PATH;
use crate::backend::persistency::device_config::{
    get_device_config, get_device_configs_from_context, save_device_config, SimplePumpBuilder,
};
use crate::backend::persistency::initialization::is_storage_loaded;
use crate::components::error_handling::{render_error, render_error_view, render_load_screen};
use crate::components::util::input_validation::{
    ValidatedNumberInput, ValidatedNumberInputParameters,
};
use crate::components::{
    DeviceBaseAttributesInput, DeviceBaseAttributesInputParameters, DeviceNotificationSettings,
    NotificationSettings, PinType,
};
use crate::Route;
use aqlib::schemas::devices::demultiplexer_data::DemultiplexerData;
use aqlib::schemas::devices::simple_pump::SimplePump;
use aqlib::schemas::devices::Devices;
use dioxus::prelude::*;
use rust_i18n::t;

/// Renders a view containing input fields to edit a [SimplePump].
/// * `esp_id` The id of the [Esp] the pump belongs to.
/// * `simple_pump_id` The id of the pump to be edited. To add a new pump, [ADD_DEVICE_PATH] shall be passed.
#[component]
pub fn EditSimplePumpView(esp_id: String, simple_pump_id: String) -> Element {
    if !is_storage_loaded() {
        return render_load_screen();
    }
    let mut saved_configs = get_device_configs_from_context();
    match get_device_config(&esp_id, &saved_configs) {
        Some(devices) => {
            if simple_pump_id == ADD_DEVICE_PATH {
                return render_view(esp_id, simple_pump_id, SimplePumpBuilder::new(), devices);
            }
            match get_simple_pump(&simple_pump_id, &devices) {
                Some(simple_pump) => {
                    return render_view(
                        esp_id,
                        simple_pump_id,
                        SimplePumpBuilder::from(&simple_pump),
                        devices,
                    );
                }
                None => {
                    let error_msg = t!(
                        "EditEspDevice_NoDeviceWithIdExistsForEspWithId",
                        device_type = t!("EditEspDevice_SimplePump"),
                        device_id = simple_pump_id,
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
    simple_pump_id: String,
    simple_pump_builder: SimplePumpBuilder,
    mut device_config: Devices,
) -> Element {
    let pump_id_u16 = simple_pump_id.parse::<u16>().ok();
    let router = router();
    let mut saved_configs = get_device_configs_from_context();

    let pump_builder_signal = use_signal(|| simple_pump_builder);

    let mut custom_error: Signal<Option<String>> = use_signal(|| None);

    let base_attributes_input_params = DeviceBaseAttributesInputParameters::new(
        pump_builder_signal().id,
        pump_builder_signal().name,
        pump_builder_signal().pin_num,
        PinType::Input,
        pump_builder_signal()
            .demultiplexer_data
            .map(|data| data.demultiplexer_id),
        pump_builder_signal()
            .demultiplexer_data
            .map(|data| data.output_num),
        device_config.demultiplexers.clone(),
        esp_id.clone(),
    );

    let new_throughput: Signal<Option<f32>> = use_signal(|| pump_builder_signal().throughput);
    let throughput_input_params = ValidatedNumberInputParameters::new(
        t!("EditSimplePump_Throughput").to_string(),
        new_throughput,
    )
    .min(0.0)
    .step("1".to_string())
    .data_testid("input-simple-pump-throughput")
    .clone();

    let notification_settings = DeviceNotificationSettings::new(
        esp_id.clone(),
        pump_builder_signal().preferred_notification_target_ids,
        pump_builder_signal().suppress_notifications,
    );

    let save = move |_| {
        if let Some(error) = (base_attributes_input_params.error)() {
            custom_error.set(Some(error));
            return;
        }

        let mut builder = pump_builder_signal();
        builder.id((base_attributes_input_params.id_and_name.id)().unwrap_or_default());
        if let Some(name) = (base_attributes_input_params.id_and_name.name)() {
            builder.name(name);
        }

        builder.throughout(new_throughput().unwrap_or_default());
        builder.pin_num((base_attributes_input_params.pin_parameters.pin_num)());

        if let Some(demux_id) = (base_attributes_input_params
            .demultiplexer_parameters
            .demultiplexer_id)()
        {
            let demux_data = DemultiplexerData {
                demultiplexer_id: demux_id,
                output_num: (base_attributes_input_params
                    .demultiplexer_parameters
                    .output_num)()
                .unwrap_or_default(),
            };
            builder.demultiplexer_data(Some(demux_data));
        } else {
            builder.demultiplexer_data(None);
        }
        builder.preferred_notification_target_ids(
            (notification_settings.preferred_notification_targets)()
        );
        builder.suppress_notifications((notification_settings.suppress_notifications)());

        let simple_pump = builder.build();
        if let Some(original_pump_id) = pump_id_u16 {
            let old_pump_index = device_config
                .simple_pumps
                .iter()
                .position(|pump| pump.id == original_pump_id);
            if let Some(idx) = old_pump_index {
                device_config.simple_pumps.remove(idx);
            }
        }

        device_config.simple_pumps.push(simple_pump);
        save_device_config(&esp_id, &device_config, &mut saved_configs);
        router.push(Route::DeviceConfigView {
            esp_id: { esp_id.clone() },
        });
    };

    rsx! {
        div { class: "view-container",

            form { class: "view-content form-content", onsubmit: save,
                label { class: "view-heading-label", {t!("EditSimplePump_SimplePumpConfiguration")} }

                {render_error(custom_error())}

                DeviceBaseAttributesInput { parameters: base_attributes_input_params }
                ValidatedNumberInput { parameters: throughput_input_params }
                NotificationSettings { notification_settings }


                button {
                    r#type: "submit",
                    class: "button primary-button",
                    "data-testid": "button-save-simple-pump",
                    {t!("EditDevice_Save")}
                }
            }
        }
    }
}

fn get_simple_pump(simple_pump_id: &str, device_config: &Devices) -> Option<SimplePump> {
    let pump_id_u16 = simple_pump_id.parse::<u16>().ok()?;
    device_config
        .simple_pumps
        .iter()
        .find(|pump| pump.id == pump_id_u16)
        .cloned()
}
