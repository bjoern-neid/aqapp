//! This module contains structs and functions used to persist ESPs on the user device.

use super::aquarium::{get_existing_aquariums, save_aquarium, Aquarium};
use crate::backend::persistency::device_config::delete_device_config;
use crate::backend::persistency::notifications::delete_notification_targets;
use crate::backend::persistency::routine::delete_routines;
use aqlib::schemas::devices::Devices;
use aqlib::schemas::notification::NotificationTargets;
use aqlib::schemas::routine::Routine;
use aqlib::AQServer;
use dioxus::prelude::{use_context, use_context_provider, Signal, Writable};
use dioxus_sdk::storage::{use_synced_storage, LocalStorage};
use rust_i18n::t;
use serde::{Deserialize, Serialize};
use std::backtrace::Backtrace;
use std::collections::{BTreeSet, HashMap};
use std::net::Ipv4Addr;
use std::sync::{Arc, Mutex};
use uuid::Uuid;
use validator::Validate;

pub const DEFAULT_SERVER_TIMEOUT_SECONDS: u64 = 2;

/// A configuration for a persisted ESP.
#[derive(Serialize, Deserialize, Clone, Debug, Validate)]
pub struct Esp {
    pub id: String,
    pub ip: Ipv4Addr,
    pub name: Option<String>,
    #[serde(skip_serializing, skip_deserializing)]
    // Use Option here to initialize on first access - serde can not create default value with given ip when deserializing
    instance: Option<Arc<Mutex<AQServer>>>,
}

/// A builder used to create instances of [Esp].
#[derive(Clone, Debug)]
pub struct EspBuilder {
    pub id: String,
    pub ip: Option<Ipv4Addr>,
    pub name: Option<String>,
}

/// The availability status of an [Esp].
#[derive(Clone, Default, Debug, PartialEq)]
pub enum EspStatus {
    #[default]
    Unknown,
    Checking,
    Available,
    Unavailable,
}

impl EspStatus {
    pub fn as_string(&self) -> String {
        match self {
            EspStatus::Unknown => t!("Esp_StatusUnknown").to_string(),
            EspStatus::Checking => t!("Esp_StatusChecking").to_string(),
            EspStatus::Available => t!("Esp_StatusAvailable").to_string(),
            EspStatus::Unavailable => t!("Esp_StatusUnavailable").to_string(),
        }
    }
}

impl PartialEq for Esp {
    fn eq(&self, other: &Self) -> bool {
        // Exclude instance since AQServer does not implement PartialEq
        self.id == other.id && self.ip == other.ip && self.name == other.name
    }
}

impl Esp {
    pub fn new() -> EspBuilder {
        EspBuilder {
            id: Uuid::new_v4().to_string(),
            ip: None,
            name: None,
        }
    }

    /// Returns the [AQServer] instance used to communicate with the respective [Esp].
    pub fn get_instance(
        &mut self,
        esps_signal: Signal<HashMap<String, Esp>>,
    ) -> &Arc<Mutex<AQServer>> {
        if self.instance.is_none() {
            self.instance = Some(Arc::new(Mutex::new(AQServer::new(
                self.ip,
                DEFAULT_SERVER_TIMEOUT_SECONDS,
            ))));
            save_esp(self, esps_signal);
        }
        // Update instance if ip has changed
        if self.instance.as_ref().unwrap().lock().unwrap().ip != self.ip {
            self.update_ip(esps_signal);
        }
        self.instance.as_ref().unwrap()
    }

    /// Sets the timeout to the custom value.
    /// Can be used for requests requiring a longer time before sending a response (e.g. WiFi scan).
    /// * `timeout_seconds` The maximum number of seconds to wait for the result of a request.
    /// * `esps_signal` Persistent storage [Signal] used to store the ESPs. Must not be retrieved conditionally.
    pub fn timeout(&mut self, timeout_seconds: u64, esps_signal: Signal<HashMap<String, Esp>>) {
        let instance = self.get_instance(esps_signal);
        instance.lock().unwrap().timeout(timeout_seconds);
    }

    /// Resets the timeout to the default value.
    /// To be used after a long running request which used [`Esp::timeout`].
    pub fn reset_timeout(&mut self, esps_signal: Signal<HashMap<String, Esp>>) {
        let instance = self.get_instance(esps_signal);
        instance
            .lock()
            .unwrap()
            .timeout(DEFAULT_SERVER_TIMEOUT_SECONDS);
    }

    fn update_ip(&mut self, esps_signal: Signal<HashMap<String, Esp>>) {
        if self.instance.is_none() {
            return;
        }
        let current_ip = self.ip;
        self.instance
            .as_ref()
            .unwrap()
            .lock()
            .unwrap()
            .ip(current_ip);
        save_esp(self, esps_signal);
    }
}

impl EspBuilder {
    /// Create an [EspBuilder] from the given [Esp] instance.
    pub fn from(esp: &Esp) -> EspBuilder {
        EspBuilder {
            id: esp.id.clone(),
            ip: Some(esp.ip),
            name: esp.name.clone(),
        }
    }

    pub fn ip(&mut self, ip: Ipv4Addr) -> &mut Self {
        self.ip = Some(ip);
        self
    }

    pub fn name(&mut self, name: Option<String>) -> &mut Self {
        self.name = name;
        self
    }

    pub fn build(&mut self) -> Esp {
        Esp {
            id: self.id.clone(),
            ip: self.ip.unwrap_or(Ipv4Addr::new(127, 0, 0, 1)),
            name: self.name.clone(),
            instance: None,
        }
    }
}

/// Initializes a persistent signal containing all saved ESPs.
/// To ensure the signal is available anywhere in the app using [use_context_provider], the function must be called in the root Dioxus component.
/// It is not sufficient to retrieve the persistent signal via use_persistent anywhere it is needed.
/// The same signal must be used throughout the app to avoid race conditions e.g. due to a write to the signal followed immediately by a redirect.
pub fn init_esps_context() {
    let empty_esps: HashMap<String, Esp> = HashMap::new();
    let esps =
        use_synced_storage::<LocalStorage, HashMap<String, Esp>>("esps".to_string(), || empty_esps);
    use_context_provider(|| esps);
}

/// Returns the [Signal] containing all stored [Esp]s from the context.
pub fn get_esps_from_context() -> Signal<HashMap<String, Esp>> {
    use_context::<Signal<HashMap<String, Esp>>>()
}

/// Returns the persisted [Esp]s.
pub fn get_existing_esps(esps_signal: Signal<HashMap<String, Esp>>) -> HashMap<String, Esp> {
    esps_signal()
}

/// Returns the persisted [Esp] with the given id or [None] if the id does not exist.
pub fn get_esp(id: &str, esps_signal: Signal<HashMap<String, Esp>>) -> Option<Esp> {
    esps_signal().get(id).cloned()
}

/// Persist the given [Esp].
pub fn save_esp(esp: &mut Esp, mut esps_signal: Signal<HashMap<String, Esp>>) {
    let mut esps = get_existing_esps(esps_signal);
    esps.insert(esp.id.clone(), esp.clone());
    dioxus::logger::tracing::info!("{}", serde_json::to_string_pretty(&esps).unwrap());
    let bt = Backtrace::force_capture();
    dioxus::logger::tracing::info!("{bt}");
    esps_signal.set(esps);
}

/// Remove the [Esp] from its assigned [Aquarium] if there is any.
fn unmap_esp(esp_id: &str) {
    if let Some(mut aquarium) = get_aquarium_mapped_to_esp(esp_id) {
        aquarium.esps.remove(esp_id);
        save_aquarium(&aquarium);
    }
}
/// Delete the [Esp] with the given id from the persistent storage if it exists.
pub fn delete_esp(
    id: &str,
    mut esps_signal: Signal<HashMap<String, Esp>>,
    mut device_configs_signal: Signal<HashMap<String, Devices>>,
    mut routines_signal: Signal<HashMap<String, Vec<Routine>>>,
    mut notification_targets_signal: Signal<HashMap<String, NotificationTargets>>,
) {
    unmap_esp(id);
    let mut esps = get_existing_esps(esps_signal);
    esps.remove(id);
    esps_signal.set(esps);

    delete_device_config(id, &mut device_configs_signal);
    delete_routines(id, &mut routines_signal);
    delete_notification_targets(id, &mut notification_targets_signal);
}

/// Returns the [Aquarium] the [Esp] with the given id id mapped to.
/// If no [Esp] with the given id exists or no [Aquarium] is mapped to it, [None] is returned.
pub fn get_aquarium_mapped_to_esp(esp_id: &str) -> Option<Aquarium> {
    get_existing_aquariums()
        .aquariums
        .into_values()
        .find(|aq| aq.esps.contains(esp_id))
}

/// Returns all [Esp] instances that are either mapped to the given [Aquarium] or are not mapped to any aquarium.
/// * `allowed_aquarium_id` - The id of the [Aquarium] of which mapped devices will be included in the result.
/// * `esps_signal` Persistent storage [Signal] used to store the ESPs. Must not be retrieved conditionally.
pub fn get_esps_not_mapped_to_other_aquariums(
    allowed_aquarium_id: String,
    esps_signal: Signal<HashMap<String, Esp>>,
) -> Vec<Esp> {
    let esps_mapped_to_other_aquariums: BTreeSet<String> = get_existing_aquariums()
        .aquariums
        .into_values()
        .filter(|aq| aq.id != allowed_aquarium_id)
        .map(|aq| aq.esps)
        .flat_map(|esps| esps.into_iter())
        .collect();

    get_existing_esps(esps_signal)
        .into_values()
        .filter(|esp| !esps_mapped_to_other_aquariums.contains(&esp.id))
        .collect()
}

/// Returns a label containing the ESP's name and ip address
pub fn create_esp_label(esp: &Esp) -> String {
    let name = esp.name.clone().unwrap_or(t!("Esp_UnnamedEsp").to_string());
    let ip = esp.ip;
    format!("{name} ({ip})")
}
