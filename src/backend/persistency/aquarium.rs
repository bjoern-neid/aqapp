use dioxus::hooks::use_signal;
use dioxus::prelude::{use_context, use_context_provider, Signal, Writable};
use dioxus_sdk::storage::{use_synced_storage, LocalStorage};
use rust_i18n::t;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeSet, HashMap};
use std::time::Duration;
// Use tokio_with_wasm instead of tokio on WASM target
use tokio_with_wasm::alias as tokio;
use uuid::Uuid;
use validator::{Validate, ValidationError};

pub const AQUARIUM_NAME_MIN_LENGTH: i32 = 1;
pub const AQUARIUM_NAME_MAX_LENGTH: i32 = 30;
pub const AQUARIUM_VOLUME_MIN: f32 = 0.0;
pub const AQUARIUM_FLOOR_HEIGHT_MIN: f32 = 0.0;
pub const AQUARIUM_TEMP_MIN: f32 = 0.0;
pub const AQUARIUM_TEMP_STEP: &str = "0.5";

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
struct StorageLoaded {
    is_loaded: bool,
}

// TODO: Move is_storage_loaded logic to separate module
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Aquariums {
    pub aquariums: HashMap<String, Aquarium>,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Validate)]
#[validate(context = Aquarium)]
pub struct Aquarium {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    #[validate(custom(function = "validate_unique_name", use_context))]
    pub name: String,
    #[serde(default)]
    pub volume_liters: f32,
    #[serde(default)]
    pub floor_height_cm: Option<f32>,
    #[serde(default)]
    pub min_temp_c: f32,
    #[serde(default)]
    pub max_temp_c: f32,
    /// The ids of the [Esp] instances mapped to this aquarium.
    pub esps: BTreeSet<String>,
}

#[derive(Clone, Debug)]
pub struct AquariumBuilder {
    pub id: String,
    pub name: String,
    pub volume_liters: Option<f32>,
    pub floor_height_cm: Option<f32>,
    pub min_temp_c: Option<f32>,
    pub max_temp_c: Option<f32>,
    /// The ids of the [Esp] instances mapped to the aquarium.
    pub esps: BTreeSet<String>,
}

impl Aquarium {
    pub fn new() -> AquariumBuilder {
        AquariumBuilder {
            id: Uuid::new_v4().to_string(),
            name: "".to_string(),
            volume_liters: None,
            floor_height_cm: None,
            min_temp_c: None,
            max_temp_c: None,
            esps: BTreeSet::new(),
        }
    }
}

impl AquariumBuilder {
    pub fn from(aquarium: &Aquarium) -> AquariumBuilder {
        AquariumBuilder {
            id: aquarium.id.clone(),
            name: aquarium.name.clone(),
            volume_liters: Some(aquarium.volume_liters.clone()),
            floor_height_cm: aquarium.floor_height_cm.clone(),
            min_temp_c: Some(aquarium.min_temp_c),
            max_temp_c: Some(aquarium.max_temp_c),
            esps: aquarium.esps.clone(),
        }
    }

    pub fn name(&mut self, name: String) -> &mut Self {
        self.name = name;
        self
    }

    pub fn volume_liters(&mut self, volume_liters: f32) -> &mut Self {
        self.volume_liters = Some(volume_liters);
        self
    }

    pub fn floor_height_cm(&mut self, floor_height_cm: Option<f32>) -> &mut Self {
        self.floor_height_cm = floor_height_cm;
        self
    }

    pub fn min_temp_c(&mut self, min_temp_c: f32) -> &mut Self {
        self.min_temp_c = Some(min_temp_c);
        self
    }

    pub fn max_temp_c(&mut self, max_temp_c: f32) -> &mut Self {
        self.max_temp_c = Some(max_temp_c);
        self
    }

    pub fn esps(&mut self, esps: BTreeSet<String>) -> &mut Self {
        self.esps = esps;
        self
    }

    pub fn add_esp(&mut self, esp_id: String) -> &mut Self {
        self.esps.insert(esp_id);
        self
    }

    pub fn remove_esp(&mut self, esp_id: String) -> &mut Self {
        self.esps.remove(&esp_id);
        self
    }

    pub fn build(&mut self) -> Aquarium {
        Aquarium {
            id: self.id.clone(),
            name: self.name.clone(),
            volume_liters: self.volume_liters.unwrap_or(0.0),
            floor_height_cm: self.floor_height_cm,
            min_temp_c: self.min_temp_c.unwrap_or(0.0),
            max_temp_c: self.max_temp_c.unwrap_or(0.0),
            esps: self.esps.clone(),
        }
    }
}

/// Initializes a persistent signal containing the JSON string describing all saved aquariums.
/// To ensure the signal is available anywhere in the app using [use_context_provider], the function must be called in the root Dioxus component.
// It is not sufficient to retrieve the persistent signal via use_persistent anywhere it is needed.
// The same signal must be used throughout the app to avoid race conditions e.g. due to a write to the signal followed immediately by a redirect.
pub fn init_aquariums_context() {
    let empty_aquariums = Aquariums {
        aquariums: HashMap::new(),
    };
    let aquariums =
        use_synced_storage::<LocalStorage, Aquariums>("aquariums".to_string(), || empty_aquariums);
    use_context_provider(|| aquariums);

    let storage_loaded = use_signal(|| StorageLoaded { is_loaded: false });
    use_context_provider(|| storage_loaded);

    // Spawn task to avoid blocking the UI since AQServer::find_servers itself is not async
    dioxus::prelude::spawn(async {
        tokio::time::sleep(Duration::from_secs(1)).await;
        let mut storage_loaded = use_context::<Signal<StorageLoaded>>();
        storage_loaded.set(StorageLoaded { is_loaded: true });
    });
}

pub fn is_storage_loaded() -> bool {
    let storage_loaded = use_context::<Signal<StorageLoaded>>();
    storage_loaded().is_loaded
}

fn get_aquariums_from_context() -> Signal<Aquariums> {
    return use_context::<Signal<Aquariums>>();
}

pub fn get_existing_aquariums() -> Aquariums {
    let aquariums = get_aquariums_from_context();
    aquariums()
}

pub fn get_aquariums_sorted() -> Vec<(String, Aquarium)> {
    let aquariums = get_existing_aquariums();
    let mut key_value_pairs: Vec<(String, Aquarium)> = aquariums.aquariums.into_iter().collect();
    key_value_pairs.sort_by(|a, b| a.1.name.cmp(&b.1.name));
    key_value_pairs
}

pub fn get_aquarium(id: &str) -> Option<Aquarium> {
    let aquariums = get_existing_aquariums();
    return aquariums.aquariums.get(id).cloned();
}

pub fn save_aquarium(aquarium: &Aquarium) {
    let mut aquariums_signal = get_aquariums_from_context();
    let mut aquariums = get_existing_aquariums();
    aquariums
        .aquariums
        .insert(aquarium.id.clone(), aquarium.clone());
    aquariums_signal.set(aquariums);
}

pub fn delete_aquarium(id: &str) {
    let mut aquariums_signal = get_aquariums_from_context();
    let mut aquariums = get_existing_aquariums();
    aquariums.aquariums.remove(id);
    aquariums_signal.set(aquariums);
}

fn validate_unique_name(new_name: &str, context: &Aquarium) -> Result<(), ValidationError> {
    let existing_aquariums = get_existing_aquariums().aquariums;
    let already_exists = existing_aquariums
        .iter()
        .filter(|aq| aq.1.name.eq(new_name))
        .filter(|aq| !aq.1.id.eq(&context.id))
        .next()
        .is_some();

    if already_exists {
        let mut error = ValidationError::new("unique");
        error.message = t!("Aquarium_NameAlreadyExists").into();
        return Err(error);
    }
    Ok(())
}
