//! This module contains functions used to send requests to the ESP in order to handle the device configuration.

use crate::backend::communication::actions::run_actions;
use crate::backend::communication::commons::get_esp_or_error;
use crate::backend::persistency::device_config::sort_device_config_by_ids;
use crate::backend::persistency::esp::{Esp, get_esp};
use aqlib::schemas::action::ds18b20_search_nodes_action::DS18B20SearchNodesAction;
use aqlib::schemas::action::tds_sensor_calibration_action::TDSSensorCalibrationAction;
use aqlib::schemas::devices::Devices;
use aqlib::units::MicroSiemensPerCentimeter;
use dioxus::signals::Signal;
use rust_i18n::t;
use std::collections::HashMap;
use std::time::Duration;
// Use tokio_with_wasm instead of tokio on WASM target
use tokio_with_wasm::alias as tokio;

const TDS_CALIBRATION_SLEEP_SECONDS: u64 = 3;

/// Uploads the given device configuration to the ESP with the given id.
/// Returns an [Err] if an ESP with the given id does not exist or the upload was not successful.
pub async fn upload_device_config(
    config: &Devices,
    esp_id: &str,
    esps_signal: Signal<HashMap<String, Esp>>,
) -> Result<(), String> {
    let mut esp = get_esp_or_error(esp_id, esps_signal).map_err(|err| err.to_string())?;
    return esp
        .get_instance()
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
    let mut esp = get_esp_or_error(&esp_id, esps_signal).map_err(|err| err.to_string())?;
    let aq_server = esp.get_instance();

    match aq_server.get_config_devices().await {
        Ok(mut device_config) => {
            sort_device_config_by_ids(&mut device_config);
            Ok(device_config)
        }
        Err(e) => Err(format!("Get device Config failed {:?}", e)),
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
        let mut result = esp
            .get_instance()
            .get_config_devices_active()
            .await
            .map_err(|err| err.to_string())?;
        sort_device_config_by_ids(&mut result);
        return Ok(result);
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
    tokio::time::sleep(Duration::from_secs(TDS_CALIBRATION_SLEEP_SECONDS)).await;
    get_config_devices_active(esp_id, esps_signal).await
}
