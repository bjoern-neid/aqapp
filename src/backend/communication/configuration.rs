//! This module contains functions used to send requests to the ESP in order to handle the device configuration.

use crate::backend::persistency::esp::{get_esp, Esp};
use aqlib::schemas::devices::Devices;
use aqlib::*;
use dioxus::logger::tracing;
use rust_i18n::t;

pub async fn load_config(config_input: String, esp: Esp) {
    dioxus::logger::tracing::info!("load_config function entered");
    dioxus::logger::tracing::info!("{config_input}");
    match serde_json::from_str::<aqlib::schemas::devices::Devices>(&config_input) {
        Ok(device_config) => {
            tracing::info!("Ok");
            dioxus::logger::tracing::info!("Device Config Parsed: {:?}", device_config);

            match upload_device_config(&device_config, &esp.id).await {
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
pub async fn upload_device_config(config: &Devices, esp_id: &str) -> Result<(), String> {
    if let Some(mut esp) = get_esp(&esp_id) {
        return esp
            .get_instance()
            .lock()
            .unwrap()
            .post_config_devices(&config)
            .await
            .map_err(|err| err.to_string());
    }
    let error_msg = t!("EditDevice_ErrorDeviceNotFound", id = esp_id).to_string();
    return Err(error_msg);
}

/// Retrieves the [Devices] saved on the ESP with the given id.
/// Returns an [Err] if an ESP with the given id does not exist or the device config could not be retrieved.
pub async fn get_config_devices(esp_id: String) -> Result<Devices, String> {
    dioxus::logger::tracing::info!("get_config_devices function entered");

    let esp_option = get_esp(&esp_id);
    if esp_option.is_none() {
        return Err(t!("EditDevice_ErrorDeviceNotFound", id = esp_id).to_string());
    }
    let mut esp = esp_option.unwrap();
    let aq_server = esp.get_instance().lock().unwrap();

    match aq_server.get_config_devices().await {
        Ok(device_config) => Ok(device_config),
        Err(e) => {
            tracing::info!("Get device Config failed");
            Err(format!("Get device Config failed {:?}", e))
        }
    }
}
