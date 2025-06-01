//! This module contains structs and functions used to persist ESPs on the user device.

use super::esp::Esp;
use aqlib::schemas::devices::Devices;
use dioxus::prelude::{use_context, use_context_provider, Signal, Writable};
use dioxus_sdk::storage::{use_synced_storage, LocalStorage};
use std::collections::HashMap;

/// Initializes a persistent signal containing a map from [Esp::id] to the locally edited [Devices].
/// To ensure the signal is available anywhere in the app using [use_context_provider], the function must be called in the root Dioxus component.
/// It is not sufficient to retrieve the persistent signal via use_persistent anywhere it is needed.
/// The same signal must be used throughout the app to avoid race conditions e.g. due to a write to the signal followed immediately by a redirect.
pub fn init_device_configs_context() {
    let empty_device_configs: HashMap<String, Devices> = HashMap::new();
    let device_configs = use_synced_storage::<LocalStorage, HashMap<String, Devices>>(
        "edited_device_configs".to_string(),
        || empty_device_configs,
    );
    use_context_provider(|| device_configs);
}

fn get_device_configs_from_context() -> Signal<HashMap<String, Devices>> {
    use_context::<Signal<HashMap<String, Devices>>>()
}

fn get_existing_device_configs() -> HashMap<String, Devices> {
    let device_configs = get_device_configs_from_context();
    device_configs()
}

/// Returns the persisted [Devices] for the given ESP id or [None] if the no config was edited for the given ESP yet.
pub fn get_device_config(esp_id: &str) -> Option<Devices> {
    let device_configs = get_existing_device_configs();
    device_configs.get(esp_id).cloned()
}

/// Persist the given device config for the given ESP.
pub fn save_device_config(esp_id: &str, config: &mut Devices) {
    let mut configs_signal = get_device_configs_from_context();
    let mut configs = get_existing_device_configs();
    configs.insert(esp_id.to_string(), config.clone());
    configs_signal.set(configs);
}

/// Delete the locally saved device config of the [Esp] with the given id if it exists.
pub fn delete_device_config(esp_id: &str) {
    let mut configs_signal = get_device_configs_from_context();
    let mut configs = get_existing_device_configs();
    configs.remove(esp_id);
    configs_signal.set(configs);
}
