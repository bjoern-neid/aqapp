//! This module contains structs and functions used to persist locally edited [NotificationTargets] on the user device.

use aqlib::schemas::notification::NotificationTargets;
use aqlib::schemas::notification::telegram_target::{SendMessageConfiguration, TelegramTarget};
use dioxus::prelude::{Signal, Writable, use_context, use_context_provider};
use dioxus::signals::Readable;
use dioxus_sdk::storage::{LocalStorage, use_synced_storage};
use std::collections::HashMap;

const MAX_RECOMMENDED_TARGET_ID: u8 = 100;

/// Initializes a persistent signal containing a map from [`Esp::id`] to the locally edited [NotificationTargets].
/// To ensure the signal is available anywhere in the app using [use_context_provider], the function must be called in the root Dioxus component.
/// It is not sufficient to retrieve the persistent signal via use_persistent anywhere it is needed.
/// The same signal must be used throughout the app to avoid race conditions e.g. due to a write to the signal followed immediately by a redirect.
pub fn init_notification_targets_context() {
    let empty_notification_targets: HashMap<String, NotificationTargets> = HashMap::new();
    let notification_targets =
        use_synced_storage::<LocalStorage, HashMap<String, NotificationTargets>>(
            "notification_targets".to_string(),
            || empty_notification_targets,
        );
    use_context_provider(|| notification_targets);
}

/// Returns the [Signal] containing all stored notification targets from the context.
pub fn get_notification_targets_from_context() -> Signal<HashMap<String, NotificationTargets>> {
    use_context::<Signal<HashMap<String, NotificationTargets>>>()
}

/// Returns the persisted [NotificationTargets] for the given ESP id or an empty default configuration if the no notification targets were saved for this ESP yet.
pub fn get_notification_targets_or_default(
    esp_id: &str,
    signal: &Signal<HashMap<String, NotificationTargets>>,
) -> NotificationTargets {
    let mut config = signal().get(esp_id).cloned().unwrap_or_default();
    sort_notification_targets_config_by_ids(&mut config);
    config
}

/// Returns the persisted [NotificationTargets] for the given ESP id or an empty default configuration if the no notification targets were saved for this ESP yet.
/// In contrast to [`get_notification_targets_or_default`] calling this method does not subscribe to the provided signal.
pub fn get_notification_targets_or_default_without_subscribing(
    esp_id: &str,
    signal: &Signal<HashMap<String, NotificationTargets>>,
) -> NotificationTargets {
    let mut config = signal
        .peek()
        .clone()
        .get(esp_id)
        .cloned()
        .unwrap_or_default();
    sort_notification_targets_config_by_ids(&mut config);
    config
}

/// Sorts the notification targets in each category by their ids to avoid showing diffs for re-ordered but unchanged elements.
pub fn sort_notification_targets_config_by_ids(config: &mut NotificationTargets) {
    config.telegram_targets.sort_by_key(|target| target.id);
}

/// Persist the given notification targets for the given ESP.
pub fn save_notification_targets(
    esp_id: &str,
    notification_targets: &NotificationTargets,
    signal: &mut Signal<HashMap<String, NotificationTargets>>,
) {
    let mut persisted_notification_targets = signal.peek().clone();
    persisted_notification_targets.insert(esp_id.to_string(), notification_targets.clone());
    dioxus::logger::tracing::info!(
        "{}",
        serde_json::to_string_pretty(&persisted_notification_targets).unwrap()
    );
    signal.set(persisted_notification_targets);
}

/// Delete the locally saved notification targets of the [Esp] with the given id if it exists.
pub fn delete_notification_targets(
    esp_id: &str,
    signal: &mut Signal<HashMap<String, NotificationTargets>>,
) {
    let mut persisted_notification_targets = signal();
    persisted_notification_targets.remove(esp_id);
    signal.set(persisted_notification_targets);
}

/// A builder used to convert a [TelegramTarget] to a format to display its attributes in a view and vice versa.
#[derive(Clone)]
pub struct TelegramTargetBuilder {
    pub id: Option<u8>,
    pub bot_token: Option<String>,
    pub chat_id: Option<String>,
    pub business_connection_id: Option<String>,
    pub message_thread_id: Option<u32>,
    pub disable_notification: Option<bool>,
    pub protect_content: Option<bool>,
    pub allow_paid_broadcast: Option<bool>,
    pub message_effect_id: Option<String>,
}

impl TelegramTargetBuilder {
    pub fn new() -> Self {
        Self {
            id: None,
            bot_token: None,
            chat_id: None,
            business_connection_id: None,
            message_thread_id: None,
            disable_notification: None,
            protect_content: None,
            allow_paid_broadcast: None,
            message_effect_id: None,
        }
    }

    pub fn from(telegram_target: &TelegramTarget) -> Self {
        Self {
            id: Some(telegram_target.id),
            bot_token: Some(telegram_target.bot_token.clone()),
            chat_id: Some(telegram_target.config.chat_id.clone()),
            business_connection_id: telegram_target.config.business_connection_id.clone(),
            message_thread_id: telegram_target.config.message_thread_id,
            disable_notification: telegram_target.config.disable_notification,
            protect_content: telegram_target.config.protect_content,
            allow_paid_broadcast: telegram_target.config.allow_paid_broadcast,
            message_effect_id: telegram_target.config.message_effect_id.clone(),
        }
    }

    pub fn id(&mut self, id: u8) -> &mut Self {
        self.id = Some(id);
        self
    }

    pub fn bot_token(&mut self, bot_token: String) -> &mut Self {
        self.bot_token = Some(bot_token);
        self
    }

    pub fn chat_id(&mut self, chat_id: String) -> &mut Self {
        self.chat_id = Some(chat_id);
        self
    }

    pub fn business_connection_id(&mut self, business_connection_id: String) -> &mut Self {
        self.business_connection_id = Some(business_connection_id);
        self
    }

    pub fn message_thread_id(&mut self, message_thread_id: u32) -> &mut Self {
        self.message_thread_id = Some(message_thread_id);
        self
    }

    pub fn disable_notification(&mut self, disable_notification: bool) -> &mut Self {
        self.disable_notification = Some(disable_notification);
        self
    }

    pub fn protect_content(&mut self, protect_content: bool) -> &mut Self {
        self.protect_content = Some(protect_content);
        self
    }

    pub fn allow_paid_broadcast(&mut self, allow_paid_broadcast: bool) -> &mut Self {
        self.allow_paid_broadcast = Some(allow_paid_broadcast);
        self
    }

    pub fn message_effect_id(&mut self, message_effect_id: String) -> &mut Self {
        self.message_effect_id = Some(message_effect_id);
        self
    }

    pub fn build(&mut self) -> TelegramTarget {
        let config = SendMessageConfiguration {
            business_connection_id: self.business_connection_id.clone(),
            chat_id: self.chat_id.clone().unwrap_or_default(),
            message_thread_id: self.message_thread_id,
            disable_notification: self.disable_notification,
            protect_content: self.protect_content,
            allow_paid_broadcast: self.allow_paid_broadcast,
            message_effect_id: self.message_effect_id.clone(),
        };

        TelegramTarget {
            id: self.id.unwrap_or_default(),
            bot_token: self.bot_token.clone().unwrap_or_default(),
            config,
        }
    }
}

/// Returns a [Vec] containing all ids assigned notification targets in the given configuration.
pub fn get_existing_notification_target_ids(notification_targets: &NotificationTargets) -> Vec<u8> {
    let mut existing_ids: Vec<u8> = Vec::new();
    existing_ids.push(notification_targets.serial_target.id);
    notification_targets
        .telegram_targets
        .iter()
        .for_each(|target| existing_ids.push(target.id));
    existing_ids
}

/// Returns whether or not the given id is already used by another notification target.
/// * `ignored_id` An optional id that is is allowed to be used by an existing target.
pub fn is_notification_target_id_unique(
    id: u8,
    ignored_id: Option<u8>,
    notification_targets: &NotificationTargets,
) -> bool {
    if let Some(ignore) = ignored_id {
        if id == ignore {
            return true;
        }
    }
    let existing_ids = get_existing_notification_target_ids(notification_targets);
    !existing_ids.contains(&id)
}

/// Returns the smallest unused notification target id for the given configuration
pub fn get_suggested_notification_target_id(notification_targets: &NotificationTargets) -> u8 {
    let existing_ids = get_existing_notification_target_ids(notification_targets);
    for id in 0..MAX_RECOMMENDED_TARGET_ID + 1 {
        if !existing_ids.contains(&id) {
            return id;
        }
    }
    0
}
