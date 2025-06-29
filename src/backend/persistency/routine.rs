//! This module contains structs and functions used to persist locally edited [Routine]s on the user's device.

use aqlib::schemas::routine::Routine;
use dioxus::prelude::{use_context, use_context_provider, Signal, Writable};
use dioxus_sdk::storage::{use_synced_storage, LocalStorage};
use std::collections::HashMap;

/// Initializes a persistent signal containing a map from [`Esp::id`] to the locally edited [Routine]s.
/// To ensure the signal is available anywhere in the app using [use_context_provider], the function must be called in the root Dioxus component.
/// It is not sufficient to retrieve the persistent signal via use_persistent anywhere it is needed.
/// The same signal must be used throughout the app to avoid race conditions e.g. due to a write to the signal followed immediately by a redirect.
pub fn init_routines_context() {
    let empty_routines: HashMap<String, Vec<Routine>> = HashMap::new();
    let routines = use_synced_storage::<LocalStorage, HashMap<String, Vec<Routine>>>(
        "edited_routines".to_string(),
        || empty_routines,
    );
    use_context_provider(|| routines);
}

/// Returns the [Signal] containing all stored [Routine]s from the context.
pub fn get_routines_from_context() -> Signal<HashMap<String, Vec<Routine>>> {
    use_context::<Signal<HashMap<String, Vec<Routine>>>>()
}

/// Returns the persisted [Routine]s for the given ESP id. An empty [Vec] is returned if no routines have been persisted for this ESP yet.
pub fn get_routines(esp_id: &str, signal: &Signal<HashMap<String, Vec<Routine>>>) -> Vec<Routine> {
    signal().get(esp_id).cloned().unwrap_or(Vec::new())
}

/// Persist the given routines config for the given ESP.
pub fn save_routines(
    esp_id: &str,
    routines: &Vec<Routine>,
    signal: &mut Signal<HashMap<String, Vec<Routine>>>,
) {
    let mut all_routines = signal();
    all_routines.insert(esp_id.to_string(), routines.clone());
    signal.set(all_routines);
}

/// Delete the locally saved [Routine]s of the [Esp] with the given id if it exists.
pub fn delete_routines(esp_id: &str, signal: &mut Signal<HashMap<String, Vec<Routine>>>) {
    let mut all_routines = signal();
    all_routines.remove(esp_id);
    signal.set(all_routines);
}
