//! This module contains functions used to send requests to the ESP in order to handle routines.

use crate::backend::communication::commons::get_esp_or_error;
use crate::backend::persistency::esp::Esp;
use crate::backend::persistency::routine::sort_routines_by_name;
use aqlib::schemas::routine::Routine;
use dioxus::signals::Signal;
use std::collections::HashMap;

/// Retrieves the routines stored on the ESP with the given id.
/// Returns an [Err] if an ESP with the given id does not exist or the request could not be executed successfully.
pub async fn get_routines_from_esp(
    esp_id: &str,
    esps_signal: Signal<HashMap<String, Esp>>,
) -> Result<Vec<Routine>, String> {
    let mut esp = get_esp_or_error(esp_id, esps_signal).map_err(|err| err.to_string())?;
    let mut routines = esp
        .get_instance()
        .get_config_routines()
        .await
        .map_err(|err| err.to_string())?;
    sort_routines_by_name(&mut routines);
    Ok(routines)
}

/// Saves the given routine configuration on the ESP with the given id.
/// Returns an [Err] if an ESP with the given id does not exist or the request could not be executed successfully.
pub async fn save_routines_on_esp(
    esp_id: &str,
    routines: &[Routine],
    esps_signal: Signal<HashMap<String, Esp>>,
) -> Result<(), String> {
    let mut esp = get_esp_or_error(esp_id, esps_signal).map_err(|err| err.to_string())?;
    return esp
        .get_instance()
        .post_config_routines(&routines)
        .await
        .map_err(|err| err.to_string());
}
