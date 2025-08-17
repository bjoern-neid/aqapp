//! This module contains utility functions used in the communication module

use crate::backend::error_handling::UserError;
use crate::backend::persistency::esp::{get_esp, Esp};
use dioxus::signals::Signal;
use std::collections::HashMap;

/// Returns the [Esp] with the given id or [UserError::EspNotFoundError] if no such ESP is saved.
pub fn get_esp_or_error(
    esp_id: &str,
    esps_signal: Signal<HashMap<String, Esp>>,
) -> Result<Esp, UserError> {
    match get_esp(esp_id, esps_signal) {
        Some(esp) => Ok(esp),
        None => Err(UserError::EspNotFoundError),
    }
}
