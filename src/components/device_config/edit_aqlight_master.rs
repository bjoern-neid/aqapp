//! This module contains the edit AQLight master view component and helper functions needed by the view.

use super::ADD_DEVICE_PATH;
use crate::backend::persistency::device_config::{
    ensure_consistent_modbus, get_aqlight_master, get_device_config_or_default,
    get_device_configs_from_context, get_pins_occupied_by_demultiplexers, replace_aqlight_master,
    save_device_config, AQLightMasterBuilder, TDSSensorBuilder,
};
use crate::backend::persistency::initialization::is_storage_loaded;
use crate::components::commons::{Checkbox, CheckboxWithTestId};
use crate::components::error_handling::{render_error_view, render_errors, render_load_screen};
use crate::components::input_validation::{ValidatedNumberInput, ValidatedNumberInputParameters};
use crate::components::{
    DS18B20NodeSelect, DeviceBaseAttributesInput, DeviceBaseAttributesInputParameters,
    DeviceIdAndNameInput, DeviceIdAndNameInputParameters, DeviceNotificationSettings, DeviceType,
    NotificationSettings, PinNumSelect, PinParameters, PinType, TargetDeviceSelect,
};
use crate::Route;
use aqlib::schemas::devices::aqlight::AQLightMaster;
use aqlib::schemas::devices::tds_sensor::{Attenuation, Calibration, Resolution, TDSSensor};
use aqlib::schemas::devices::Devices;
use dioxus::html::g::rx;
use dioxus::prelude::*;
use rust_i18n::t;
use serde::de;
use strum::IntoEnumIterator;

const CALIBRATION_VALUE_MIN: f32 = 0.01;
const CALIBRATION_VALUE_DEFAULT: f32 = 1.0;

/// Renders a view containing input fields to edit an [AQLightMaster].
/// * `esp_id` The id of the [Esp] the AQLight master belongs to.
/// * `aqlight_master_id` The id of the AQLight master to be edited. To add a new master, [ADD_DEVICE_PATH] shall be passed.
#[component]
pub fn EditAqlightMasterView(esp_id: String, aqlight_master_id: String) -> Element {
    let saved_configs = get_device_configs_from_context();
    if !is_storage_loaded() {
        return render_load_screen();
    }
    let devices = get_device_config_or_default(&esp_id, &saved_configs);
    if aqlight_master_id == ADD_DEVICE_PATH {
        return render_view(
            esp_id,
            aqlight_master_id,
            AQLightMasterBuilder::new(),
            devices,
        );
    }
    match get_aqlight_master(&aqlight_master_id, &devices) {
        Some(aqlight_master) => {
            return render_view(
                esp_id,
                aqlight_master_id,
                AQLightMasterBuilder::from(&aqlight_master),
                devices,
            );
        }
        None => {
            let error_msg = t!(
                "EditEspDevice_NoDeviceWithIdExistsForEspWithId",
                device_type = t!("EditEspDevice_AQLightMaster"),
                device_id = aqlight_master_id,
                esp_id = esp_id
            )
            .to_string();
            return render_error_view(error_msg);
        }
    }
}

fn render_view(
    esp_id: String,
    aqlight_master_id: String,
    aqlight_master_builder: AQLightMasterBuilder,
    mut device_config: Devices,
) -> Element {
    let id_u16 = aqlight_master_id.parse::<u16>().ok();
    let router = router();
    let mut saved_configs = get_device_configs_from_context();

    let mut custom_errors: Signal<Vec<String>> = use_signal(Vec::new);
    let mut builder_signal = use_signal(|| aqlight_master_builder.clone());
    let device_config_signal = use_signal(|| device_config);
    let esp_id_signal = use_signal(|| esp_id.clone());

    let id_and_name_parameters = DeviceIdAndNameInputParameters::new(
        aqlight_master_builder.id,
        aqlight_master_builder.name,
        esp_id.clone(),
    );

    let mut new_rx_pin = use_signal(|| aqlight_master_builder.rx_pin.clone());
    let mut new_tx_pin = use_signal(|| aqlight_master_builder.tx_pin.clone());
    let mut new_rs_485_pin = use_signal(|| aqlight_master_builder.rs_485.clone());
    let new_nodes = use_signal(|| aqlight_master_builder.nodes.clone());

    // Use existing modbus pins if other AQLight master already exists for given ESP
    use_effect(move || {
        if let Some(master) = get_existing_aqlight_master(device_config_signal()) {
            new_rx_pin.set(Some(master.rx));
            new_tx_pin.set(Some(master.tx));
            new_rs_485_pin.set(master.rs_485);
        }
    });

    let available_demultiplexers = device_config_signal().demultiplexers.clone();
    let occupied_pins = get_pins_occupied_by_demultiplexers(available_demultiplexers);
    let rx_pin_parameters =
        PinParameters::new_with_occupied_pins(new_rx_pin, PinType::Input, occupied_pins.clone());
    let tx_pin_parameters = PinParameters::new_with_occupied_pins(
        new_tx_pin,
        PinType::InputOutput,
        occupied_pins.clone(),
    );
    let rs_485_pin_parameters = PinParameters::new_with_occupied_pins(
        new_rs_485_pin,
        PinType::InputOutput,
        occupied_pins.clone(),
    );

    let notification_settings = DeviceNotificationSettings::new(
        esp_id.clone(),
        aqlight_master_builder.preferred_notification_target_ids,
        aqlight_master_builder.suppress_notifications,
    );

    let mut validate = move || {
        let mut errors: Vec<String> = Vec::new();
        if let Some(error) = (id_and_name_parameters.error)() {
            errors.push(error);
        }

        let mut builder = AQLightMasterBuilder::new();
        builder.id((id_and_name_parameters.id)().unwrap_or_default());
        if let Some(name) = (id_and_name_parameters.name)() {
            builder.name(name);
        }
        if let Some(rx_pin) = (new_rx_pin)() {
            builder.rx_pin(rx_pin);
        } else {
            errors.push(
                t!(
                    "Validation_ErrorOptionMustBeSome",
                    label = t!("EditAQLightMaster_RxPin")
                )
                .to_string(),
            );
        }
        if let Some(tx_pin) = (new_tx_pin)() {
            builder.tx_pin(tx_pin);
        } else {
            errors.push(
                t!(
                    "Validation_ErrorOptionMustBeSome",
                    label = t!("EditAQLightMaster_TxPin")
                )
                .to_string(),
            );
        }
        builder.rs_485_pin(new_rs_485_pin());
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

            let aqlight_master = builder_signal().build();
            replace_aqlight_master(&esp_id, aqlight_master.clone(), id_u16, &mut saved_configs);
            ensure_consistent_modbus(
                &esp_id_signal(),
                saved_configs,
                aqlight_master.rx,
                aqlight_master.tx,
                aqlight_master.rs_485,
            );
            router.push(Route::DeviceConfigView {
                esp_id: { esp_id_clone.clone() },
            });
        }
    };

    rsx! {
        div { class: "view-container",

            form { class: "view-content form-content", onsubmit: save,
                label { class: "view-heading-label",
                    {t!("EditAQLightMaster_AQLightMasterConfiguration")}
                }

                {render_errors(custom_errors())}

                DeviceIdAndNameInput { parameters: id_and_name_parameters }

                if get_existing_aqlight_master(device_config_signal()).is_some() {
                    span { class: "show-line-breaks",
                        {t!("EditAQLightMaster_MasterAlreadyExistsConsistentModbusWillBeEnsured")}
                    }
                }

                PinNumSelect {
                    parameters: rx_pin_parameters,
                    label: t!("EditAQLightMaster_RxPin").to_string(),
                    data_testid: "select-aqlight-master-rx-pin-num".to_string(),
                }
                PinNumSelect {
                    parameters: tx_pin_parameters,
                    label: t!("EditAQLightMaster_TxPin").to_string(),
                    data_testid: "select-aqlight-master-tx-pin-num".to_string(),
                }

                PinNumSelect {
                    parameters: rs_485_pin_parameters,
                    label: t!("EditAQLightMaster_Rs_485").to_string(),
                    data_testid: "select-aqlight-master-rs-485-pin-num".to_string(),
                }

                NotificationSettings { notification_settings }

                button {
                    r#type: "submit",
                    class: "button primary-button",
                    "data-testid": "button-save-aqlight-master",
                    {t!("EditDevice_Save")}
                }
            }
        }
    }
}

fn get_existing_aqlight_master(device_config: Devices) -> Option<AQLightMaster> {
    device_config.aqlight.first().cloned()
}
