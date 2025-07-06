//! This module contains functions used to send requests to the ESP in order to run actions.

use crate::backend::error_handling::UserError;
use crate::backend::persistency::esp::get_esp;
use aqlib::schemas::action::Action;
use rust_i18n::t;

/// Attempts to run the given [Action] on the ESP with the given id.
pub async fn run_actions(esp_id: &str, action: &Action) -> Result<(), UserError> {
    let esp_option = get_esp(esp_id);
    if esp_option.is_none() {
        return Err(UserError::EspNotFoundError);
    }

    let mut esp = esp_option.unwrap();
    let aq_server = esp.get_instance().lock().unwrap();

    dioxus::logger::tracing::info!("Action: {:?}", action);
    match aq_server.post_action_run(action).await {
        Ok(_) => Ok(()),
        Err(e) => Err(UserError::RequestExecutionFailedError {
            what: t!("Actions_RunActionRequest").to_string(),
            why: e.to_string(),
        }),
    }
}
