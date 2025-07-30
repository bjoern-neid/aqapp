//! This module contains functions used to send requests to the ESP in order to handle routines.

use crate::backend::persistency::esp::{get_esp, Esp};
use aqlib::schemas::routine::Routine;
use dioxus::signals::Signal;
use rust_i18n::t;
use std::collections::HashMap;

/// Retrieves the routines stored on the ESP with the given id.
/// Returns an [Err] if an ESP with the given id does not exist or the request could not be executed successfully.
pub async fn get_routines_from_esp(
    esp_id: &str,
    esps_signal: Signal<HashMap<String, Esp>>,
) -> Result<Vec<Routine>, String> {
    if let Some(mut esp) = get_esp(&esp_id, esps_signal) {
        return esp
            .get_instance(esps_signal)
            .lock()
            .unwrap()
            .get_config_routines()
            .await
            .map_err(|err| err.to_string());
    }
    let error_msg = t!("EditDevice_ErrorDeviceNotFound", id = esp_id).to_string();
    return Err(error_msg);
}

/// Saves the given routine configuration on the ESP with the given id.
/// Returns an [Err] if an ESP with the given id does not exist or the request could not be executed successfully.
pub async fn save_routines_on_esp(
    esp_id: &str,
    routines: &[Routine],
    esps_signal: Signal<HashMap<String, Esp>>,
) -> Result<(), String> {
    if let Some(mut esp) = get_esp(&esp_id, esps_signal) {
        return esp
            .get_instance(esps_signal)
            .lock()
            .unwrap()
            .post_config_routines(&routines)
            .await
            .map_err(|err| err.to_string());
    }
    let error_msg = t!("EditDevice_ErrorDeviceNotFound", id = esp_id).to_string();
    return Err(error_msg);
}
