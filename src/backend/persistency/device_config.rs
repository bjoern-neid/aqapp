//! This module contains structs and functions used to persist ESPs on the user device.

use super::esp::Esp;
use aqlib::schemas::devices::demultiplexer_data::DemultiplexerData;
use aqlib::schemas::devices::ds18b20::{DS18B20Master, DS18B20Node};
use aqlib::schemas::devices::simple_pump::SimplePump;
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

pub fn get_device_configs_from_context() -> Signal<HashMap<String, Devices>> {
    use_context::<Signal<HashMap<String, Devices>>>()
}

fn get_existing_device_configs() -> HashMap<String, Devices> {
    let device_configs = get_device_configs_from_context();
    device_configs()
}

/// Returns the persisted [Devices] for the given ESP id or [None] if the no config was edited for the given ESP yet.
pub fn get_device_config(
    esp_id: &str,
    signal: &Signal<HashMap<String, Devices>>,
) -> Option<Devices> {
    signal().get(esp_id).cloned()
}

/// Persist the given device config for the given ESP.
pub fn save_device_config(
    esp_id: &str,
    config: &Devices,
    signal: &mut Signal<HashMap<String, Devices>>,
) {
    let mut configs = signal();
    configs.insert(esp_id.to_string(), config.clone());
    signal.set(configs);
}

/// Delete the locally saved device config of the [Esp] with the given id if it exists.
pub fn delete_device_config(esp_id: &str, signal: &mut Signal<HashMap<String, Devices>>) {
    let mut configs = signal();
    configs.remove(esp_id);
    signal.set(configs);
}

#[derive(Clone)]
pub struct SimplePumpBuilder {
    pub id: Option<u16>,
    pub name: Option<String>,
    pub throughput: Option<f32>,
    pub pin_num: Option<u8>,
    pub demultiplexer_data: Option<DemultiplexerData>,
}

impl SimplePumpBuilder {
    pub fn new() -> Self {
        Self {
            id: None,
            name: None,
            throughput: None,
            pin_num: None,
            demultiplexer_data: None,
        }
    }

    pub fn from(simple_pump: &SimplePump) -> Self {
        Self {
            id: Some(simple_pump.id),
            name: Some(simple_pump.name.clone()),
            throughput: Some(simple_pump.throughput),
            pin_num: simple_pump.pin_num,
            demultiplexer_data: simple_pump.demultiplexer_data.clone(),
        }
    }

    pub fn id(&mut self, id: u16) -> &mut Self {
        self.id = Some(id);
        self
    }

    pub fn name(&mut self, name: String) -> &mut Self {
        self.name = Some(name);
        self
    }

    pub fn throughout(&mut self, throughput: f32) -> &mut Self {
        self.throughput = Some(throughput);
        self
    }

    pub fn pin_num(&mut self, pin_num: Option<u8>) -> &mut Self {
        self.pin_num = pin_num;
        self
    }

    pub fn demultiplexer_data(
        &mut self,
        demultiplexer_data: Option<DemultiplexerData>,
    ) -> &mut Self {
        self.demultiplexer_data = demultiplexer_data;
        self
    }

    pub fn build(&mut self) -> SimplePump {
        SimplePump {
            id: self.id.unwrap_or_default(),
            name: self.name.clone().unwrap_or_default(),
            throughput: self.throughput.unwrap_or_default(),
            pin_num: self.pin_num,
            demultiplexer_data: self.demultiplexer_data.clone(),
            preferred_notification_target_ids: Vec::new(),
            suppress_notifications: false,
        }
    }
}

#[derive(Clone)]
pub struct DS18B20Builder {
    pub id: Option<u16>,
    pub name: Option<String>,
    pub pin_num: Option<u8>,
    pub nodes: Vec<DS18B20Node>,
}

impl DS18B20Builder {
    pub fn new() -> Self {
        Self {
            id: None,
            name: None,
            pin_num: None,
            nodes: Vec::new(),
        }
    }

    pub fn from(sensor: &DS18B20Master) -> Self {
        Self {
            id: Some(sensor.id),
            name: Some(sensor.name.clone()),
            pin_num: Some(sensor.pin_num),
            nodes: sensor.nodes.clone(),
        }
    }

    pub fn id(&mut self, id: u16) -> &mut Self {
        self.id = Some(id);
        self
    }

    pub fn name(&mut self, name: String) -> &mut Self {
        self.name = Some(name);
        self
    }

    pub fn pin_num(&mut self, pin_num: Option<u8>) -> &mut Self {
        self.pin_num = pin_num;
        self
    }

    pub fn build(&mut self) -> DS18B20Master {
        DS18B20Master {
            id: self.id.unwrap_or_default(),
            name: self.name.clone().unwrap_or_default(),
            pin_num: self.pin_num.unwrap_or_default(),
            nodes: self.nodes.clone(),
            preferred_notification_target_ids: Vec::new(),
            suppress_notifications: false,
        }
    }
}
