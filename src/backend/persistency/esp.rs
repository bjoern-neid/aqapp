//! This module contains structs and functions used to persist ESPs on the user device.

use super::aquarium::{get_existing_aquariums, Aquarium};
use aqlib::AQServer;
use dioxus::prelude::{use_context, use_context_provider, Signal, Writable};
use dioxus_sdk::storage::{use_persistent, use_synced_storage, LocalStorage};
use rust_i18n::t;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeSet, HashMap};
use std::net::Ipv4Addr;
use std::sync::{Arc, Mutex};
use uuid::Uuid;
use validator::Validate;

/// A mapping of ids of [Esp] instances to the respective instance.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Esps {
    pub esps: HashMap<String, Esp>,
}

/// A configuration for a persisted ESP.
#[derive(Serialize, Deserialize, Clone, Debug, Validate)]
pub struct Esp {
    pub id: String,
    pub ip: Ipv4Addr,
    #[serde(skip_serializing, skip_deserializing)]
    // Use Option here to initialize on first access - serde can not create default value with given ip when deserializing
    instance: Option<Arc<Mutex<AQServer>>>,
    #[serde(skip_serializing, skip_deserializing)]
    pub status: EspStatus,
}

/// The availability status of an [Esp].
#[derive(Clone, Default, Debug, PartialEq)]
pub enum EspStatus {
    #[default]
    Unknown,
    Available,
    Unavailable,
}

impl EspStatus {
    pub fn as_string(&self) -> String {
        match self {
            EspStatus::Unknown => t!("Esp_StatusUnknown").to_string(),
            EspStatus::Available => t!("Esp_StatusAvailable").to_string(),
            EspStatus::Unavailable => t!("Esp_StatusUnavailable").to_string(),
        }
    }
}

impl PartialEq for Esp {
    fn eq(&self, other: &Self) -> bool {
        // Exclude instance since AQServer does not implement PartialEq
        self.id == other.id && self.ip == other.ip && self.status == other.status
    }
}

#[derive(Clone, Copy)]
struct EspsSignal {
    signal: Signal<Esps>,
}

impl Esp {
    pub fn new(ip: Ipv4Addr) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            ip,
            instance: None,
            status: EspStatus::Unknown,
        }
    }

    /// Returns the [AQServer] instance used to communicate with the respective [Esp].
    pub fn get_instance(&mut self) -> &Arc<Mutex<AQServer>> {
        if self.instance.is_none() {
            self.instance = Some(Arc::new(Mutex::new(AQServer::new(self.ip, 2))));
        }
        save_esp(self);
        self.instance.as_ref().unwrap()
    }
}

/// Initializes a persistent signal containing all saved ESPs.
/// To ensure the signal is available anywhere in the app using [use_context_provider], the function must be called in the root Dioxus component.
/// It is not sufficient to retrieve the persistent signal via use_persistent anywhere it is needed.
/// The same signal must be used throughout the app to avoid race conditions e.g. due to a write to the signal followed immediately by a redirect.
pub fn init_esps_context() {
    let empty_esps = Esps {
        esps: HashMap::new(),
    };
    let aquariums = use_synced_storage::<LocalStorage, Esps>("esps".to_string(), || empty_esps);
    use_context_provider(|| EspsSignal { signal: aquariums });
}

fn get_esps_from_context() -> Signal<Esps> {
    use_context::<EspsSignal>().signal
}

/// Returns the persisted [Esps].
pub fn get_existing_esps() -> Esps {
    let esps = get_esps_from_context();
    esps()
}

/// Returns the persisted [Esp] with the given id or [None] if the id does not exist.
pub fn get_esp(id: &str) -> Option<Esp> {
    let esps = get_existing_esps();
    esps.esps.get(id).cloned()
}

/// Persist the given [Esp].
pub fn save_esp(esp: &Esp) {
    let mut esps_signal = get_esps_from_context();
    let mut esps = get_existing_esps();
    esps.esps.insert(esp.id.clone(), esp.clone());
    esps_signal.set(esps);
}

/// Delete the [Esp] with the given id from the persistent storage if it exists.
pub fn delete_esp(id: &str) {
    let mut esps_signal = get_esps_from_context();
    let mut esps = get_existing_esps();
    esps.esps.remove(id);
    esps_signal.set(esps);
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
pub fn get_esps_not_mapped_to_other_aquariums(allowed_aquarium_id: String) -> Vec<Esp> {
    let esps_mapped_to_other_aquariums: BTreeSet<String> = get_existing_aquariums()
        .aquariums
        .into_values()
        .filter(|aq| aq.id != allowed_aquarium_id)
        .map(|aq| aq.esps)
        .flat_map(|esps| esps.into_iter())
        .collect();

    get_existing_esps()
        .esps
        .into_values()
        .filter(|esp| !esps_mapped_to_other_aquariums.contains(&esp.id))
        .collect()
}
