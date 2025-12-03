//! This module contains functions used to send requests to the ESP in order to handle the notification target configuration.
//! Additionally methods to use the Telegram API are provided.

use crate::backend::communication::commons::get_esp_or_error;
use crate::backend::error_handling::UserError;
use crate::backend::persistency::esp::Esp;
use crate::backend::persistency::notifications::sort_notification_targets_config_by_ids;
use aqlib::schemas::notification::NotificationTargets;
use dioxus::signals::Signal;
use reqwest::StatusCode;
use rust_i18n::t;
use std::collections::HashMap;

const TELEGRAM_BOT_API_URL: &str = "https://api.telegram.org/bot";

/// Retrieves the [NotificationTargets] saved on the ESP with the given id.
/// Returns an [Err] if an ESP with the given id does not exist or the notification targets could not be retrieved.
pub async fn get_notification_targets_from_esp(
    esp_id: &str,
    esps_signal: Signal<HashMap<String, Esp>>,
) -> Result<NotificationTargets, UserError> {
    let mut esp = get_esp_or_error(esp_id, esps_signal)?;
    let aq_server = esp.get_instance();

    let mut result = aq_server
        .get_config_notification_targets()
        .await
        .map_err(|err| UserError::RequestExecutionFailedError {
            what: t!("Notifications_GetNotificationTargets").to_string(),
            why: err.to_string(),
        })?;
    sort_notification_targets_config_by_ids(&mut result);
    Ok(result)
}

/// Uploads the given notification targets to the ESP with the given id.
/// Returns an [Err] if an ESP with the given id does not exist or the upload was not successful.
pub async fn upload_notification_targets(
    esp_id: &str,
    notification_targets: &NotificationTargets,
    esps_signal: Signal<HashMap<String, Esp>>,
) -> Result<(), UserError> {
    let mut esp = get_esp_or_error(&esp_id, esps_signal)?;
    let aq_server = esp.get_instance();

    aq_server
        .post_config_notification_targets(notification_targets)
        .await
        .map_err(|err| UserError::RequestExecutionFailedError {
            what: t!("Notifications_UploadNotificationTargets").to_string(),
            why: err.to_string(),
        })
}

/// Returns [true] if the given Telegram bot token is valid.
/// If it is invalid or the Telegram API can not be reached, [false] is returned
pub async fn is_telegram_bot_token_valid(bot_token: &str) -> bool {
    let request_url = format!("{}{}/getMe", TELEGRAM_BOT_API_URL, bot_token);
    is_request_ok(&request_url).await
}

/// Returns [true] if the given Telegram bot token is valid.
/// If it is invalid, the bot token is invalid or the Telegram API can not be reached, [false] is returned
pub async fn is_telegram_chat_id_valid(bot_token: &str, chat_id: &str) -> bool {
    let request_url = format!(
        "{}{}/getChat?chat_id={}",
        TELEGRAM_BOT_API_URL, bot_token, chat_id
    );
    is_request_ok(&request_url).await
}

/// Returns [true] if the HTTP GET request with the given URL returns status OK (200).
/// If the request returns a different status code or can not be made, [false] is returned
async fn is_request_ok(request_url: &str) -> bool {
    let response = reqwest::get(request_url).await;
    match response {
        Ok(value) => matches!(value.status(), StatusCode::OK),
        Err(_err) => false,
    }
}
