use dioxus::signals::Readable;
use serde::{Deserialize, Serialize};
use dioxus::prelude::Signal;
use dioxus::prelude::Writable;
use uuid::Uuid;
use dioxus_sdk::storage::use_persistent;
use std::collections::HashMap;
use dioxus::prelude::use_context;

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Aquariums {
    pub aquariums: HashMap<String, Aquarium>
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Aquarium {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub volume_liters: f32,
    #[serde(default)]
    pub floor_height_cm: Option<f32>
}

#[derive(Clone, Debug)]
pub struct AquariumBuilder {
    pub id: String,
    pub name: String,
    pub volume_liters: Option<f32>,
    pub floor_height_cm: Option<f32>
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
            floor_height_cm: None
        }
    }
}

impl AquariumBuilder {

    pub fn from(aquarium: &Aquarium) -> AquariumBuilder {
        AquariumBuilder {
            id: aquarium.id.clone(),
            name: aquarium.name.clone(),
            volume_liters: Some(aquarium.volume_liters.clone()),
            floor_height_cm: aquarium.floor_height_cm.clone()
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

    pub fn build(&mut self) -> Aquarium {
        Aquarium {
            id: self.id.clone(),
            name: self.name.clone(),
            volume_liters: self.volume_liters.unwrap_or(0.0),
            floor_height_cm: self.floor_height_cm
        }
    }
}



pub fn get_aquariums_signal() -> Signal<String> {
    let empty_aquariums = Aquariums {aquariums: HashMap::new()};
    let empty_aquariums_json = serde_json::to_string(&empty_aquariums).unwrap();
    return use_persistent("aquariums", || empty_aquariums_json);
}

pub fn get_aquariums_from_context() -> AquariumsJson {
    return use_context::<AquariumsJson>();
}

pub fn get_existing_aquariums(aquariums_json: &AquariumsJson) -> Aquariums {
    let existing_aquariums = serde_json::from_str::<Aquariums>(&aquariums_json.signal.read()).unwrap();
    existing_aquariums
}

pub fn add_aquarium(mut aquariums_json: Signal<String>) -> () {
    let new_aquarium = Aquarium {id: Uuid::new_v4().to_string(), name: "aquarium1".to_string(), volume_liters: 5.0, floor_height_cm: None};

        let mut aquariums = serde_json::from_str::<Aquariums>(&aquariums_json()).unwrap();
        aquariums.aquariums.insert(new_aquarium.id.clone(), new_aquarium);
        let new_aquarium_json = serde_json::to_string(&aquariums).unwrap();
        aquariums_json.set(new_aquarium_json);
}

pub fn get_aquarium(id: String) -> Option<Aquarium> {
    let json = get_aquariums_from_context();
    let aquariums = get_existing_aquariums(&json);
    return aquariums.aquariums.get(&id).cloned();
}

pub fn save_aquarium(aquarium: &Aquarium) -> () {
    let mut json = get_aquariums_from_context();
    let mut aquariums = get_existing_aquariums(&json);
    aquariums.aquariums.insert(aquarium.id.clone(), aquarium.clone());

    let new_aquarium_json = serde_json::to_string(&aquariums).unwrap();
    json.signal.set(new_aquarium_json);
}