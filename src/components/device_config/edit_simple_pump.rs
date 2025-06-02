use crate::backend::calculations::aquarium::dimensions_cm_to_liters;
use crate::backend::communication::connection::get_esp_status;
use crate::backend::persistency::aquarium::*;
use crate::backend::persistency::device_config::{
    get_device_config, get_device_configs_from_context, save_device_config, SimplePumpBuilder,
};
use crate::backend::persistency::esp::{
    get_aquarium_mapped_to_esp, get_esp, save_esp, Esp, EspBuilder, EspStatus,
};
use crate::components::error_handling::{render_error_view, render_errors, render_load_screen};
use crate::components::input_validation::render_esp_status;
use crate::components::persistency::AquariumSelect;
use crate::components::util::input_validation::{
    retrieve_validation_messages, ValidatedFloatInput, ValidatedFloatInputParameters,
    ValidatedTextInput, ValidatedTextInputParameters,
};
use crate::Route;
use aqlib::schemas::devices::simple_pump::SimplePump;
use aqlib::schemas::devices::Devices;
use dioxus::prelude::*;
use rust_i18n::t;
use std::net::Ipv4Addr;
use validator::ValidateArgs;

pub const ADD_PUMP_PATH: &str = "add";

#[component]
pub fn EditSimplePumpView(esp_id: String, simple_pump_id: String) -> Element {
    if !is_storage_loaded() {
        return render_load_screen();
    }
    let mut saved_configs = get_device_configs_from_context();
    match get_device_config(&esp_id, &saved_configs) {
        Some(devices) => {
            if simple_pump_id == ADD_PUMP_PATH {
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

    let new_id: Signal<Option<f32>> =
        use_signal(|| Some(f32::from(pump_builder_signal().id.unwrap_or_default())));
    let id_input_params =
        ValidatedFloatInputParameters::new(t!("EditEspDevice_Id").to_string(), new_id)
            .min(0.0)
            .step("1".to_string())
            .clone();

    let new_name: Signal<Option<String>> = use_signal(|| pump_builder_signal().name);
    let name_input_params =
        ValidatedTextInputParameters::new(t!("EditEspDevice_Name").to_string(), new_name)
            .required(false)
            .clone();

    let new_throughput: Signal<Option<f32>> = use_signal(|| pump_builder_signal().throughput);
    let throughput_input_params = ValidatedFloatInputParameters::new(
        t!("EditSimplePump_Throughput").to_string(),
        new_throughput,
    )
    .min(0.0)
    .step("1".to_string())
    .clone();

    let new_pin_num: Signal<Option<f32>> =
        use_signal(|| Some(f32::from(pump_builder_signal().pin_num.unwrap_or_default())));
    let pin_num_input_params =
        ValidatedFloatInputParameters::new(t!("EditEspDevice_PinNumber").to_string(), new_pin_num)
            .min(0.0)
            .step("1".to_string())
            .clone();

    let save = move |_| {
        let mut builder = pump_builder_signal();
        builder.id(new_id().unwrap() as u16);
        if let Some(name) = new_name() {
            builder.name(name);
        }
        builder.throughout(new_throughput().unwrap_or_default());
        builder.pin_num(new_pin_num().map(|pin| pin as u8));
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

                ValidatedFloatInput { parameters: id_input_params }
                ValidatedTextInput { parameters: name_input_params }
                ValidatedFloatInput { parameters: throughput_input_params }
                ValidatedFloatInput { parameters: pin_num_input_params }

                button { r#type: "submit", class: "button primary-button", {t!("EditDevice_Save")} }
            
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
