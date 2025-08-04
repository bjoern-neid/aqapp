//! This module contains functions used to send requests to the ESP in order to handle routines.

use crate::backend::communication::commons::get_esp_or_error;
use crate::backend::persistency::esp::get_esp;
use aqlib::schemas::routine::Routine;
use rust_i18n::t;

/// Retrieves the routines stored on the ESP with the given id.
/// Returns an [Err] if an ESP with the given id does not exist or the request could not be executed successfully.
pub async fn get_routines_from_esp(esp_id: &str) -> Result<Vec<Routine>, String> {
    let mut esp = get_esp_or_error(esp_id).map_err(|err| err.to_string())?;
    return esp
        .get_instance()
        .lock()
        .unwrap()
        .get_config_routines()
        .await
        .map_err(|err| err.to_string());
}

/// Saves the given routine configuration on the ESP with the given id.
/// Returns an [Err] if an ESP with the given id does not exist or the request could not be executed successfully.
pub async fn save_routines_on_esp(esp_id: &str, routines: &[Routine]) -> Result<(), String> {
    let mut esp = get_esp_or_error(esp_id).map_err(|err| err.to_string())?;
    return esp
        .get_instance()
        .lock()
        .unwrap()
        .post_config_routines(&routines)
        .await
        .map_err(|err| err.to_string());
}
