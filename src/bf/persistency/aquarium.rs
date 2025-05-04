use dioxus::signals::Readable;
use serde::{Deserialize, Serialize};
use dioxus::prelude::Signal;
use dioxus::prelude::Writable;
use dioxus_sdk::storage::use_persistent;
use uuid::Uuid;
use validator::Validate;
use validator::ValidationError;
use std::collections::HashMap;
use dioxus::prelude::use_context;
use dioxus::prelude::use_context_provider;
use dioxus::prelude::use_effect;
use rust_i18n::t;

pub const AQUARIUM_NAME_MIN_LENGTH: i32 = 1;
pub const AQUARIUM_NAME_MAX_LENGTH: i32 = 30;
pub const AQUARIUM_VOLUME_MIN: f32 = 0.0;
pub const AQUARIUM_FLOOR_HEIGHT_MIN: f32 = 0.0;
pub const AQUARIUM_TEMP_MIN: f32 = 0.0;
pub const AQUARIUM_TEMP_STEP: &str = "0.5";

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Aquariums {
    pub aquariums: HashMap<String, Aquarium>,
    pub loaded: bool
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
    pub max_temp_c: f32
}

#[derive(Clone, Debug)]
pub struct AquariumBuilder {
    pub id: String,
    pub name: String,
    pub volume_liters: Option<f32>,
    pub floor_height_cm: Option<f32>,
    pub min_temp_c: Option<f32>,
    pub max_temp_c: Option<f32>
}

#[derive(Clone, Copy)]
pub struct AquariumsJson{
    pub signal: Signal<String>
}

impl Aquarium {
    pub fn new() -> AquariumBuilder {
        AquariumBuilder {
            id: Uuid::new_v4().to_string(),
            name: "".to_string(),
            volume_liters: None,
            floor_height_cm: None,
            min_temp_c: None,
            max_temp_c: None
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
            max_temp_c: Some(aquarium.max_temp_c)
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

    pub fn build(&mut self) -> Aquarium {
        Aquarium {
            id: self.id.clone(),
            name: self.name.clone(),
            volume_liters: self.volume_liters.unwrap_or(0.0),
            floor_height_cm: self.floor_height_cm,
            min_temp_c: self.min_temp_c.unwrap_or(0.0),
            max_temp_c: self.max_temp_c.unwrap_or(0.0)
        }
    }
}

/// Initializes a persistent signal containing the JSON string describing all saved aquariums.
/// To ensure the signal is available anywhere in the app using [use_context_provider], the function must be called in the root Dioxus component.
// It is not sufficient to retrieve the persistent signal via use_persistent anywhere it is needed.
// The same signal must be used throughout the app to avoid race conditions e.g. due to a write to the signal followed immediately by a redirect.
pub fn init_aquariums_context() {
    let empty_aquariums = Aquariums {aquariums: HashMap::new(), loaded: false};
    let empty_aquariums_json = serde_json::to_string(&empty_aquariums).unwrap();
    let aquariums = use_persistent("aquariums", || empty_aquariums_json);
    use_context_provider(|| AquariumsJson{signal: aquariums});
}

fn get_aquariums_from_context() -> Signal<String> {
    return use_context::<AquariumsJson>().signal;
}

pub fn get_existing_aquariums() -> Aquariums {
    let mut aquariums_json = get_aquariums_from_context();
    let existing_aquariums = serde_json::from_str::<Aquariums>(&aquariums_json()).unwrap();
    let mut existing_aquariums_clone = existing_aquariums.clone();

    // persistent signal must be written in different reactive scope than where it is read. Otherwise an infinite loop occurs because 
    // writing triggers a rerun of all reactive scopes that are subscribed to the signal.
    use_effect(move || {
        existing_aquariums_clone.loaded = true;
        let new_aquarium_json = serde_json::to_string(&existing_aquariums_clone).unwrap();
        aquariums_json.set(new_aquarium_json);
        });

    existing_aquariums
}

pub fn get_aquariums_sorted() -> Vec<(String, Aquarium)> {
    let aquariums = get_existing_aquariums();
    let mut key_value_pairs: Vec<(String, Aquarium)> = aquariums.aquariums.into_iter().collect();
    key_value_pairs.sort_by(|a, b| a.1.name.cmp(&b.1.name));
    key_value_pairs
}

pub fn get_aquarium(id: &str) -> (Option<Aquarium>, bool) {
    let aquariums = get_existing_aquariums();
    return (aquariums.aquariums.get(id).cloned(), aquariums.loaded);
}


pub fn save_aquarium(aquarium: &Aquarium) -> () {
    let mut aquariums_json = get_aquariums_from_context();
    let mut aquariums = get_existing_aquariums();
    aquariums.aquariums.insert(aquarium.id.clone(), aquarium.clone());

    let new_aquarium_json = serde_json::to_string(&aquariums).unwrap();
    aquariums_json.set(new_aquarium_json);
}

pub fn delete_aquarium(id: &str) -> () {
    let mut aquariums_json = get_aquariums_from_context();
    let mut aquariums = get_existing_aquariums();
    aquariums.aquariums.remove(id);

    let new_aquarium_json = serde_json::to_string(&aquariums).unwrap();
    aquariums_json.set(new_aquarium_json);
}

fn validate_unique_name(new_name: &str, context: &Aquarium) -> Result<(), ValidationError> {
    let existing_aquariums = get_existing_aquariums().aquariums;
    let already_exists = existing_aquariums.iter().filter(|aq| aq.1.name.eq(new_name)).filter(|aq| !aq.1.id.eq(&context.id)).next().is_some();

    if already_exists {
        let mut error = ValidationError::new("unique");
        error.message = t!("Aquarium_NameAlreadyExists").into();
        return Err(ValidationError::new("unique"));
    }
    Ok(())
}