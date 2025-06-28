//! This module contains functions used to send requests to the ESP in order to run actions.

use crate::backend::persistency::esp::get_esp;
use aqlib::schemas::action::action_type::ActionType;
use aqlib::schemas::action::Action;
use dioxus::logger::tracing;

/// Attempts to run a simple pump action with the given parameters on the esp with the id `esp_id`.
pub async fn run_actions(esp_id: String, pump_id: u16, ml: u16) {
    let esp_option = get_esp(&esp_id);
    if esp_option.is_none() {
        return;
    }
    let action = Action {
        action_type: ActionType::SimplePumpAmountAction,
        action_target_id: Some(pump_id),
        simple_pump_amount_action_amount: Some(ml as f32),
        ds18b20_notify_temperature_action_node_name: None,
        notification_target_ids: Vec::new(),
        notify_action_message: None,
        notify_action_severity_level: None,
        notify_action_source: None,
    };

    dioxus::logger::tracing::info!("run_actions function entered");

    let mut esp = esp_option.unwrap();
    let aq_server = esp.get_instance().lock().unwrap();

    dioxus::logger::tracing::info!("Action: {:?}", action);
    match aq_server.post_action_run(&action).await {
        Ok(_) => tracing::info!("Post action dev ok"),
        Err(e) => tracing::info!("Post action dev failed"),
    }
}
