//! This module contains functions used to send requests to the ESP in order to handle the device configuration.

use crate::backend::communication::commons::get_esp_or_error;
use crate::backend::error_handling::UserError;
use aqlib::schemas::notification::NotificationTargets;
use rust_i18n::t;

/// Retrieves the [NotificationTargets] saved on the ESP with the given id.
/// Returns an [Err] if an ESP with the given id does not exist or the notification targets could not be retrieved.
pub async fn get_notification_targets(esp_id: String) -> Result<NotificationTargets, UserError> {
    let mut esp = get_esp_or_error(&esp_id)?;
    let aq_server = esp.get_instance().lock().unwrap();

    aq_server
        .get_config_notification_targets()
        .await
        .map_err(|err| UserError::RequestExecutionFailedError {
            what: t!("Notifications_GetNotificationTargets"),
            why: err.to_string(),
        })
}

/// Uploads the given notification targets to the ESP with the given id.
/// Returns an [Err] if an ESP with the given id does not exist or the upload was not successful.
pub async fn upload_device_config(
    notification_targets: &NotificationTargets,
    esp_id: &str,
) -> Result<(), UserError> {
    let mut esp = get_esp_or_error(&esp_id)?;
    let aq_server = esp.get_instance().lock().unwrap();

    aq_server
        .post_config_notification_targets(&vec![*notification_targets])
        .await
        .map_err(|err| UserError::RequestExecutionFailedError {
            what: t!("Notifications_UploadNotificationTargets"),
            why: err.to_string(),
        })
}
