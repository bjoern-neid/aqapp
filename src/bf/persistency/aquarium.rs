use serde::{Deserialize, Serialize};
use dioxus::prelude::Signal;
use dioxus::prelude::Writable;
use uuid::Uuid;
use dioxus_sdk::storage::use_persistent;
use std::collections::HashMap;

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



pub fn get_aquariums_signal() -> Signal<String> {
    let empty_aquariums = Aquariums {aquariums: HashMap::new()};
    let empty_aquariums_json = serde_json::to_string(&empty_aquariums).unwrap();
    return use_persistent("aquariums", || empty_aquariums_json);
}

pub fn get_existing_aquariums(aquariums_json: &Signal<String>) -> Aquariums {
    let existing_aquariums = serde_json::from_str::<Aquariums>(&aquariums_json()).unwrap();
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
    let json = get_aquariums_signal();
    let aquariums = get_existing_aquariums(&json);
    return aquariums.aquariums.get(&id).cloned();
}

pub fn save_aquarium(aquarium: &Aquarium) -> () {
    let mut json = get_aquariums_signal();
    let mut aquariums = get_existing_aquariums(&json);
    aquariums.aquariums.insert(aquarium.id.clone(), aquarium.clone());

    let new_aquarium_json = serde_json::to_string(&aquariums).unwrap();
    json.set(new_aquarium_json);
}