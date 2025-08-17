//! This module contains functions used to send requests to the ESP in order to handle the device configuration.

use crate::backend::communication::actions::run_actions;
use crate::backend::communication::commons::get_esp_or_error;
use crate::backend::persistency::esp::{get_esp, Esp};
use aqlib::schemas::action::ds18b20_search_nodes_action::DS18B20SearchNodesAction;
use aqlib::schemas::action::tds_sensor_calibration_action::TDSSensorCalibrationAction;
use aqlib::schemas::devices::Devices;
use aqlib::units::MicroSiemensPerCentimeter;
use dioxus::logger::tracing;
use dioxus::signals::Signal;
use rust_i18n::t;
use std::collections::HashMap;

pub async fn load_config(
    config_input: String,
    esp: Esp,
    esps_signal: Signal<HashMap<String, Esp>>,
) {
    dioxus::logger::tracing::info!("load_config function entered");
    dioxus::logger::tracing::info!("{config_input}");
    match serde_json::from_str::<aqlib::schemas::devices::Devices>(&config_input) {
        Ok(device_config) => {
            tracing::info!("Ok");
            dioxus::logger::tracing::info!("Device Config Parsed: {:?}", device_config);

            match upload_device_config(&device_config, &esp.id, esps_signal).await {
                Ok(_) => tracing::info!("Post config dev ok{:?}", device_config),
                Err(e) => eprintln!("Failed dev conf: {}", e),
            }
        }
        Err(e) => {
            eprintln!("Failed to parse WiFi configuration: {}", e);
            dioxus::logger::tracing::info!("load_config ERROR");
        }
    }
}

/// Uploads the given device configuration to the ESP with the given id.
/// Returns an [Err] if an ESP with the given id does not exist or the upload was not successful.
pub async fn upload_device_config(
    config: &Devices,
    esp_id: &str,
    esps_signal: Signal<HashMap<String, Esp>>,
) -> Result<(), String> {
    let mut esp = get_esp_or_error(esp_id, esps_signal).map_err(|err| err.to_string())?;
    return esp
        .get_instance(esps_signal)
        .lock()
        .unwrap()
        .post_config_devices(&config)
        .await
        .map_err(|err| err.to_string());
}

/// Retrieves the [Devices] saved on the ESP with the given id.
/// Returns an [Err] if an ESP with the given id does not exist or the device config could not be retrieved.
pub async fn get_config_devices(
    esp_id: String,
    esps_signal: Signal<HashMap<String, Esp>>,
) -> Result<Devices, String> {
    dioxus::logger::tracing::info!("get_config_devices function entered");

    let mut esp = get_esp_or_error(&esp_id, esps_signal).map_err(|err| err.to_string())?;
    let aq_server = esp.get_instance(esps_signal).lock().unwrap();

    match aq_server.get_config_devices().await {
        Ok(device_config) => Ok(device_config),
        Err(e) => {
            tracing::info!("Get device Config failed");
            Err(format!("Get device Config failed {:?}", e))
        }
    }
}

/// Retrieves the active device config of the given ESP.
/// After running the [DS18B20SearchNodesAction], the active config contains the connected nodes for the DS18B20 master specified in the action if it has no nodes configured yet.
/// Returns an [Err] if an ESP with the given id does not exist or the active device config could not be retrieved.
pub async fn get_config_devices_active(
    esp_id: String,
    esps_signal: Signal<HashMap<String, Esp>>,
) -> Result<Devices, String> {
    if let Some(mut esp) = get_esp(&esp_id, esps_signal) {
        return esp
            .get_instance(esps_signal)
            .lock()
            .unwrap()
            .get_config_devices_active()
            .await
            .map_err(|err| err.to_string());
    }
    let error_msg = t!("EditDevice_ErrorDeviceNotFound", id = esp_id).to_string();
    Err(error_msg)
}

/// Tries to discover nodes of the given DS18B20 master and returns the active device configuration containing the nodes.
/// In order for nodes to be discovered no nodes must be manually configured for the given master.
/// Returns an [Err] if an ESP with the given id does not exist or the active device config could not be retrieved.
pub async fn get_config_devices_with_discovered_ds18b20_nodes(
    esp_id: String,
    ds18b20_master_id: u16,
    esps_signal: Signal<HashMap<String, Esp>>,
) -> Result<Devices, String> {
    let search_nodes_action = DS18B20SearchNodesAction {
        action_target_id: ds18b20_master_id,
    };
    run_actions(&esp_id, &search_nodes_action.into(), esps_signal)
        .await
        .map_err(|err| err.to_string())?;
    get_config_devices_active(esp_id, esps_signal).await
}

/// Tries to calibrate the given TDS sensor and returns the active device configuration containing the calibrated sensor.
/// Returns an [Err] if an ESP with the given id does not exist or the active device config could not be retrieved.
pub async fn get_config_devices_with_calibrated_tds_sensor(
    esp_id: String,
    tds_sensor_id: u16,
    electrical_conductivity: MicroSiemensPerCentimeter,
    esps_signal: Signal<HashMap<String, Esp>>,
) -> Result<Devices, String> {
    let calibration_action = TDSSensorCalibrationAction {
        action_target_id: tds_sensor_id,
        electrical_conductivity,
    };
    run_actions(&esp_id, &calibration_action.into(), esps_signal)
        .await
        .map_err(|err| err.to_string())?;
    get_config_devices_active(esp_id, esps_signal).await
}
