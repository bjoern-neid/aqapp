use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Aquariums {
    pub aquariums: Vec<Aquarium>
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