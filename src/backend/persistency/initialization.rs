//! This module contains structs and functions used to retrieve and set the loaded state of persistent storage signals.

use dioxus::hooks::{use_context, use_context_provider, use_signal};
use dioxus::signals::{Signal, Writable};
use serde::{Deserialize, Serialize};
use std::time::Duration;
// Use tokio_with_wasm instead of tokio on WASM target
use tokio_with_wasm::alias as tokio;

// The time in milliseconds to wait for the initialization of the persistent storage signals before setting StorageLoaded::is_loaded to true
const WAIT_TIME_MS: u64 = 1000;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
struct StorageLoaded {
    is_loaded: bool,
}

/// Initializes a signal containing a [bool] value which indicates if the persistent storage has been initialized.
/// To ensure the signal is available anywhere in the app using [use_context_provider], the function must be called in the root Dioxus component.
/// This method shall be called once after initializing all persistent storage signals
/// It is not sufficient to retrieve the persistent signal via use_persistent anywhere it is needed.
/// The same signal must be used throughout the app to avoid race conditions e.g. due to a write to the signal followed immediately by a redirect.
pub fn initialize_storage_loaded_signal() {
    let storage_loaded = use_signal(|| StorageLoaded { is_loaded: false });
    use_context_provider(|| storage_loaded);
}

/// After waiting for a specified amount of time, sets the signal indicating that the persistent storage is available.
/// This must only be called once inside an effect in the main app component to avoid issues.
pub fn set_storage_available() {
    // Delay setting the signal to true to wait for persistent signals to be initialized
    dioxus::prelude::spawn(async {
        tokio::time::sleep(Duration::from_millis(WAIT_TIME_MS)).await;
        let mut storage_loaded = use_context::<Signal<StorageLoaded>>();
        storage_loaded.set(StorageLoaded { is_loaded: true });
    });
}

/// Returns whether the signal containing the initialization state of the persistent storage has been set to true.
pub fn is_storage_loaded() -> bool {
    let storage_loaded = use_context::<Signal<StorageLoaded>>();
    storage_loaded().is_loaded
}
