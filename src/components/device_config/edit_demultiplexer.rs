//! This module contains the edit demultiplexer view component and helper functions needed by the view.

use super::ADD_DEVICE_PATH;
use crate::backend::persistency::device_config::{
    get_device_config_or_default, get_device_configs_from_context, get_pins_occupied_by_any_device,
    save_device_config, DemultiplexerBuilder, DemultiplexerPinConfig,
};
use crate::backend::persistency::initialization::is_storage_loaded;
use crate::components::error_handling::{render_error_view, render_errors, render_load_screen};
use crate::components::{
    DeviceIdAndNameInput, DeviceIdAndNameInputParameters, PinNumSelect, PinParameters, PinType,
};
use crate::Route;
use aqlib::schemas::devices::demultiplexer::Demultiplexer;
use aqlib::schemas::devices::Devices;
use dioxus::prelude::*;
use rust_i18n::t;
const SELECT_PINS_MIN_LENGTH: usize = 2;

/// Renders a view containing input fields to edit a [Demultiplexer].
/// * `esp_id` The id of the [Esp] the device belongs to.
/// * `demultiplexer_id` The id of the [Demultiplexer] to be edited. To add a new demultiplexer, [ADD_DEVICE_PATH] shall be passed.
#[component]
pub fn EditDemultiplexerView(esp_id: String, demultiplexer_id: String) -> Element {
    if !is_storage_loaded() {
        return render_load_screen();
    }
    let saved_configs = get_device_configs_from_context();
    let devices = get_device_config_or_default(&esp_id, &saved_configs);
    if demultiplexer_id == ADD_DEVICE_PATH {
        return render_view(
            esp_id,
            demultiplexer_id,
            DemultiplexerBuilder::new(),
            devices,
        );
    }
    match get_demultiplexer(&demultiplexer_id, &devices) {
        Some(sensor) => {
            return render_view(
                esp_id,
                demultiplexer_id,
                DemultiplexerBuilder::from(&sensor),
                devices,
            );
        }
        None => {
            let error_msg = t!(
                "EditEspDevice_NoDeviceWithIdExistsForEspWithId",
                device_type = t!("EditEspDevice_Demultiplexer"),
                device_id = demultiplexer_id,
                esp_id = esp_id
            )
            .to_string();
            return render_error_view(error_msg);
        }
    }
}

fn render_view(
    esp_id: String,
    demultiplexer_id: String,
    demultiplexer_builder: DemultiplexerBuilder,
    mut device_config: Devices,
) -> Element {
    let demultiplexer_id_u16 = demultiplexer_id.parse::<u16>().ok();
    let router = router();
    let mut saved_configs = get_device_configs_from_context();

    let demultiplexer_builder_signal = use_signal(|| demultiplexer_builder.clone());

    let mut custom_errors: Signal<Vec<String>> = use_signal(Vec::new);

    let id_and_name_parameters = DeviceIdAndNameInputParameters::new(
        demultiplexer_builder.id,
        demultiplexer_builder.name,
        esp_id.clone(),
    );

    let new_en_pin_num = use_signal(|| demultiplexer_builder.en_pin_num);
    let new_sig_pin_num = use_signal(|| demultiplexer_builder.sig_pin_num);
    let mut select_pins = use_signal(|| demultiplexer_builder.select_pin_nums);
    let additional_select_pin: Signal<Option<u8>> = use_signal(|| None);
    let demux_pin_config = DemultiplexerPinConfig {
        demux_id: demultiplexer_builder.id,
        en_pin_num: new_en_pin_num,
        sig_pin_num: new_sig_pin_num,
        select_pins,
        additional_select_pin,
    };
    let occupied_pins = get_pins_occupied_by_any_device_except_current_demultiplexer(
        &device_config,
        &demux_pin_config,
    );

    let en_pin_parameters = PinParameters::new_with_occupied_pins(
        new_en_pin_num,
        PinType::InputOutput,
        occupied_pins.clone(),
    );
    let sig_pin_parameters = PinParameters::new_with_occupied_pins(
        new_sig_pin_num,
        PinType::InputOutput,
        occupied_pins.clone(),
    );
    let additional_select_pin_parameters = PinParameters::new_with_occupied_pins(
        additional_select_pin,
        PinType::InputOutput,
        occupied_pins.clone(),
    );

    let mut validate = move || {
        let mut errors: Vec<String> = Vec::new();
        if let Some(error) = (id_and_name_parameters.error)() {
            errors.push(error);
        }
        if (sig_pin_parameters.pin_num)().is_none() {
            errors.push(t!("EditDemultiplexer_ErrorSignalPinMustBeSet").to_string());
        }
        if select_pins().len() < SELECT_PINS_MIN_LENGTH {
            errors.push(t!("EditDemultiplexer_ErrorNotEnoughSelectPins").to_string());
        }
        custom_errors.set(errors.clone());
        errors.is_empty()
    };

    let save = move |_| {
        if !validate() {
            return;
        }

        let mut builder = demultiplexer_builder_signal();
        builder.id((id_and_name_parameters.id)().unwrap_or_default());
        if let Some(name) = (id_and_name_parameters.name)() {
            builder.name(name);
        }
        builder.en_pin_num((en_pin_parameters.pin_num)());
        builder.sig_pin_num((sig_pin_parameters.pin_num)().unwrap_or_default());
        builder.select_pin_nums(select_pins());
        let demultiplexer = builder.build();
        if let Some(original_demultiplexer_id) = demultiplexer_id_u16 {
            let old_demultiplexer_index = device_config
                .demultiplexers
                .iter()
                .position(|demultiplexer| demultiplexer.id == original_demultiplexer_id);
            if let Some(idx) = old_demultiplexer_index {
                device_config.demultiplexers.remove(idx);
            }
        }

        device_config.demultiplexers.push(demultiplexer);
        save_device_config(&esp_id, &device_config, &mut saved_configs);
        router.push(Route::DeviceConfigView {
            esp_id: { esp_id.clone() },
        });
    };

    rsx! {
        div { class: "view-container",

            form { class: "view-content form-content", onsubmit: save,
                label { class: "view-heading-label",
                    {t!("EditDemultiplexer_DemultiplexerConfiguration")}
                }

                {render_errors(custom_errors())}

                DeviceIdAndNameInput { parameters: id_and_name_parameters }

                PinNumSelect {
                    parameters: en_pin_parameters,
                    label: t!("EditDemultipelxer_EnablePinNumber").to_string(),
                    data_testid: "select-demultiplexer-en-pin-num".to_string(),
                }

                PinNumSelect {
                    parameters: sig_pin_parameters,
                    label: t!("EditDemultipelxer_SignalPinNumber").to_string(),
                    data_testid: "select-demultiplexer-sig-pin-num".to_string(),
                }

                PinNumSelect {
                    parameters: additional_select_pin_parameters,
                    label: t!("EditDemultipelxer_AddSelectPin").to_string(),
                    data_testid: "select-demultiplexer-additional-select-pin-num".to_string(),
                }

                button {
                    class: "button primary-button button-small",
                    r#type: "button",
                    onclick: move |_| {
                        if let Some(pin) = additional_select_pin() {
                            let mut pins = select_pins();
                            if pins.iter().find(|p| **p == pin).is_none() {
                                pins.push(pin);
                                select_pins.set(pins);
                            }
                        }
                    },
                    "data-testid": "button-demultiplexer-add-select-pin",
                    {t!("EditDemultipelxer_AddSelectPin")}
                }

                label { class: "input-label", {t!("EditDemultiplexer_SelectPins")} }

                table { "data-testid": "table-demultiplexer-select-pins",
                    tr {
                        th { {t!("EditDemultiplexer_GpioPin")} }
                        th { {t!("EditDemultiplexer_GpioPinActions")} }
                    }
                    {select_pins().into_iter().map(|pin| rsx! {
                        tr {
                            td { class: "table-cell-text", "{pin}" }
                            td {
                                div { class: "table-cell-content",
                                    button {
                                        class: "button button-small button-red",
                                        r#type: "button",
                                        onclick: move |_| {
                                            let mut pins = select_pins();
                                            pins.retain(|x| *x != pin);
                                            select_pins.set(pins);
                                        },
                                        "data-testid": "button-demultiplexer-remove-select-pin",
                                        {t!("EditDemultiplexer_Remove")}
                                    }
                                }
                            }
                        }
                    })}
                }

                button {
                    r#type: "submit",
                    class: "button primary-button",
                    "data-testid": "button-demultiplexer-save",
                    {t!("EditDevice_Save")}
                }
            }
        }
    }
}

fn get_demultiplexer(demultiplexer_id: &str, device_config: &Devices) -> Option<Demultiplexer> {
    let demultiplexer_id_u16 = demultiplexer_id.parse::<u16>().ok()?;
    device_config
        .demultiplexers
        .iter()
        .find(|demultiplexer| demultiplexer.id == demultiplexer_id_u16)
        .cloned()
}

/// Returns all GPIO pins occupied by any device or the `current_demultiplexer`. Those pins shall not be re-used for another demultiplexer.
/// * `device_config` The device configuration of the [ESP] currently being edited.
/// * `current_demultiplexer` The [DemultiplexerPinConfig] of the [Demultiplexer] currently being edited.
fn get_pins_occupied_by_any_device_except_current_demultiplexer(
    device_config: &Devices,
    current_demultiplexer: &DemultiplexerPinConfig,
) -> Vec<u8> {
    let mut occupied_pins =
        get_pins_occupied_by_any_device(device_config, current_demultiplexer.demux_id);

    if let Some(pin) = (current_demultiplexer.en_pin_num)() {
        occupied_pins.push(pin)
    }
    if let Some(pin) = (current_demultiplexer.sig_pin_num)() {
        occupied_pins.push(pin)
    }
    if let Some(pin) = (current_demultiplexer.additional_select_pin)() {
        occupied_pins.push(pin)
    }
    occupied_pins.extend((current_demultiplexer.select_pins)().iter());

    occupied_pins
}
