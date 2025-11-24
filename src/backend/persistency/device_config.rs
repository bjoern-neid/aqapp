//! This module contains structs and functions used to persist locally edited [Devices] configurations on the user device.

use aqlib::schemas::devices::Devices;
use aqlib::schemas::devices::aqlight::{AQLightMaster, AQLightNode};
use aqlib::schemas::devices::demultiplexer::Demultiplexer;
use aqlib::schemas::devices::demultiplexer_data::DemultiplexerData;
use aqlib::schemas::devices::ds18b20::{DS18B20Master, DS18B20Node, MeasureResolution};
use aqlib::schemas::devices::simple_pump::SimplePump;
use aqlib::schemas::devices::simple_sensor::SimpleSensor;
use aqlib::schemas::devices::tds_sensor::{Attenuation, Calibration, Resolution, TDSSensor};
use aqlib::units::DegreesCelsius;
use dioxus::prelude::{Signal, Writable, use_context, use_context_provider};
use dioxus::signals::Readable;
use dioxus_sdk::storage::{LocalStorage, use_synced_storage};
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

/// Returns the [Signal] containing all stored device configs from the context.
pub fn get_device_configs_from_context() -> Signal<HashMap<String, Devices>> {
    use_context::<Signal<HashMap<String, Devices>>>()
}

/// Returns the persisted [Devices] for the given ESP id or an empty default device configuration if no config was persisted for the ESP yet.
pub fn get_device_config_or_default(
    esp_id: &str,
    signal: &Signal<HashMap<String, Devices>>,
) -> Devices {
    let mut devices = signal().get(esp_id).cloned().unwrap_or_default();
    sort_device_config_by_ids(&mut devices);
    devices
}

/// Returns the persisted [Devices] for the given ESP id or an empty default device configuration if no config was persisted for the ESP yet.
/// In contrast to [`get_device_config_or_default`] calling this method does not subscribe to the given [Signal].
pub fn get_device_config_or_default_without_subscribing(
    esp_id: &str,
    signal: &Signal<HashMap<String, Devices>>,
) -> Devices {
    let mut devices = signal.peek().get(esp_id).cloned().unwrap_or_default();
    sort_device_config_by_ids(&mut devices);
    devices
}

/// Sorts the devices in each category by their ids to avoid showing diffs for re-ordered but unchanged elements.
pub fn sort_device_config_by_ids(device_config: &mut Devices) {
    device_config.simple_pumps.sort_by_key(|device| device.id);
    device_config.demultiplexers.sort_by_key(|device| device.id);
    device_config.ds18b20.sort_by_key(|device| device.id);
    device_config.simple_sensors.sort_by_key(|device| device.id);
    device_config.tds_sensors.sort_by_key(|device| device.id);
    device_config.aqlight.sort_by_key(|device| device.id);
}

/// Persist the given device config for the given ESP.
pub fn save_device_config(
    esp_id: &str,
    config: &Devices,
    signal: &mut Signal<HashMap<String, Devices>>,
) {
    let mut configs = signal.peek().clone();
    configs.insert(esp_id.to_string(), config.clone());
    dioxus::logger::tracing::info!("{}", serde_json::to_string_pretty(&configs).unwrap());
    signal.set(configs);
}

/// Delete the locally saved device config of the [Esp] with the given id if it exists.
pub fn delete_device_config(esp_id: &str, signal: &mut Signal<HashMap<String, Devices>>) {
    let mut configs = signal();
    configs.remove(esp_id);
    signal.set(configs);
}

/// A builder used to convert a [SimplePump] to a format to display its attributes in a view and vice versa.
#[derive(Clone)]
pub struct SimplePumpBuilder {
    pub id: Option<u16>,
    pub name: Option<String>,
    pub throughput: Option<f32>,
    pub pin_num: Option<u8>,
    pub demultiplexer_data: Option<DemultiplexerData>,
    pub preferred_notification_target_ids: Vec<u8>,
    pub suppress_notifications: bool,
}

impl SimplePumpBuilder {
    pub fn new() -> Self {
        Self {
            id: None,
            name: None,
            throughput: None,
            pin_num: None,
            demultiplexer_data: None,
            preferred_notification_target_ids: Vec::new(),
            suppress_notifications: false,
        }
    }

    pub fn from(simple_pump: &SimplePump) -> Self {
        Self {
            id: Some(simple_pump.id),
            name: Some(simple_pump.name.clone()),
            throughput: Some(simple_pump.throughput),
            pin_num: simple_pump.pin_num,
            demultiplexer_data: simple_pump.demultiplexer_data.clone(),
            preferred_notification_target_ids: simple_pump
                .preferred_notification_target_ids
                .clone(),
            suppress_notifications: simple_pump.suppress_notifications,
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

    pub fn preferred_notification_target_ids(
        &mut self,
        preferred_notification_target_ids: Vec<u8>,
    ) -> &mut Self {
        self.preferred_notification_target_ids = preferred_notification_target_ids;
        self
    }

    pub fn suppress_notifications(&mut self, suppress_notifications: bool) -> &mut Self {
        self.suppress_notifications = suppress_notifications;
        self
    }

    pub fn build(&mut self) -> SimplePump {
        SimplePump {
            id: self.id.unwrap_or_default(),
            name: self.name.clone().unwrap_or_default(),
            throughput: self.throughput.unwrap_or_default(),
            pin_num: self.pin_num,
            demultiplexer_data: self.demultiplexer_data.clone(),
            preferred_notification_target_ids: self.preferred_notification_target_ids.clone(),
            suppress_notifications: self.suppress_notifications,
        }
    }
}

/// A builder used to convert a [DS18B20Master] to a format to display its attributes in a view and vice versa.
#[derive(Clone, Debug)]
pub struct DS18B20Builder {
    pub id: Option<u16>,
    pub name: Option<String>,
    pub pin_num: Option<u8>,
    pub nodes: Vec<DS18B20Node>,
    pub preferred_notification_target_ids: Vec<u8>,
    pub suppress_notifications: bool,
}

impl DS18B20Builder {
    pub fn new() -> Self {
        Self {
            id: None,
            name: None,
            pin_num: None,
            nodes: Vec::new(),
            preferred_notification_target_ids: Vec::new(),
            suppress_notifications: false,
        }
    }

    pub fn from(sensor: &DS18B20Master) -> Self {
        Self {
            id: Some(sensor.id),
            name: Some(sensor.name.clone()),
            pin_num: Some(sensor.pin_num),
            nodes: sensor.nodes.clone(),
            preferred_notification_target_ids: sensor.preferred_notification_target_ids.clone(),
            suppress_notifications: sensor.suppress_notifications,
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

    pub fn preferred_notification_target_ids(
        &mut self,
        preferred_notification_target_ids: Vec<u8>,
    ) -> &mut Self {
        self.preferred_notification_target_ids = preferred_notification_target_ids;
        self
    }

    pub fn suppress_notifications(&mut self, suppress_notifications: bool) -> &mut Self {
        self.suppress_notifications = suppress_notifications;
        self
    }

    pub fn build(&mut self) -> DS18B20Master {
        DS18B20Master {
            id: self.id.unwrap_or_default(),
            name: self.name.clone().unwrap_or_default(),
            pin_num: self.pin_num.unwrap_or_default(),
            nodes: self.nodes.clone(),
            preferred_notification_target_ids: self.preferred_notification_target_ids.clone(),
            suppress_notifications: self.suppress_notifications,
        }
    }
}

#[derive(Clone, Debug)]
pub struct DS18B20NodeBuilder {
    pub name: Option<String>,
    pub rom_code: Option<u64>,
    pub measure_resolution: MeasureResolution,
}

/// A builder used to convert a [DS18B20Node] to a format to display its attributes in a view and vice versa.
impl DS18B20NodeBuilder {
    pub fn new() -> Self {
        Self {
            name: None,
            rom_code: None,
            measure_resolution: MeasureResolution::default(),
        }
    }

    pub fn from(node: &DS18B20Node) -> Self {
        Self {
            name: Some(node.name.clone()),
            rom_code: Some(node.rom_code),
            measure_resolution: node.measure_resolution.clone(),
        }
    }

    pub fn name(&mut self, name: String) -> &mut Self {
        self.name = Some(name);
        self
    }

    pub fn rom_code(&mut self, rom_code: u64) -> &mut Self {
        self.rom_code = Some(rom_code);
        self
    }

    pub fn measure_resolution(&mut self, measure_resolution: MeasureResolution) -> &mut Self {
        self.measure_resolution = measure_resolution;
        self
    }

    pub fn build(&mut self) -> DS18B20Node {
        DS18B20Node {
            name: self.name.clone().unwrap_or_default(),
            rom_code: self.rom_code.unwrap_or_default(),
            measure_resolution: self.measure_resolution.clone(),
        }
    }
}

/// A builder used to convert a [SimpleSensor] to a format to display its attributes in a view and vice versa.
#[derive(Clone)]
pub struct SimpleSensorBuilder {
    pub id: Option<u16>,
    pub name: Option<String>,
    pub pin_num: Option<u8>,
    pub preferred_notification_target_ids: Vec<u8>,
    pub suppress_notifications: bool,
}

impl SimpleSensorBuilder {
    pub fn new() -> Self {
        Self {
            id: None,
            name: None,
            pin_num: None,
            preferred_notification_target_ids: Vec::new(),
            suppress_notifications: false,
        }
    }

    pub fn from(simple_sensor: &SimpleSensor) -> Self {
        Self {
            id: Some(simple_sensor.id),
            name: Some(simple_sensor.name.clone()),
            pin_num: Some(simple_sensor.pin_num),
            preferred_notification_target_ids: simple_sensor
                .preferred_notification_target_ids
                .clone(),
            suppress_notifications: simple_sensor.suppress_notifications,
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

    pub fn preferred_notification_target_ids(
        &mut self,
        preferred_notification_target_ids: Vec<u8>,
    ) -> &mut Self {
        self.preferred_notification_target_ids = preferred_notification_target_ids;
        self
    }

    pub fn suppress_notifications(&mut self, suppress_notifications: bool) -> &mut Self {
        self.suppress_notifications = suppress_notifications;
        self
    }

    pub fn build(&mut self) -> SimpleSensor {
        SimpleSensor {
            id: self.id.unwrap_or_default(),
            name: self.name.clone().unwrap_or_default(),
            pin_num: self.pin_num.unwrap_or_default(),
            preferred_notification_target_ids: self.preferred_notification_target_ids.clone(),
            suppress_notifications: self.suppress_notifications,
        }
    }
}

/// A builder used to convert a [TDSSensor] to a format to display its attributes in a view and vice versa.
#[derive(Clone)]
pub struct TDSSensorBuilder {
    pub id: Option<u16>,
    pub name: Option<String>,
    pub pin_num: Option<u8>,
    pub calibration_value: Option<f32>,
    pub attenuation: Attenuation,
    pub calibration: Calibration,
    pub resolution: Resolution,
    pub temperature_sensor_id: Option<u16>,
    pub temperature_sensor_node_name: Option<String>,
    pub static_temperature: Option<DegreesCelsius>,
    pub preferred_notification_target_ids: Vec<u8>,
    pub suppress_notifications: bool,
}

impl TDSSensorBuilder {
    pub fn new() -> Self {
        Self {
            id: None,
            name: None,
            pin_num: None,
            calibration_value: None,
            attenuation: Attenuation::default(),
            calibration: Calibration::default(),
            resolution: Resolution::default(),
            temperature_sensor_id: None,
            temperature_sensor_node_name: None,
            static_temperature: None,
            preferred_notification_target_ids: Vec::new(),
            suppress_notifications: false,
        }
    }

    pub fn from(tds_sensor: &TDSSensor) -> Self {
        Self {
            id: Some(tds_sensor.id),
            name: Some(tds_sensor.name.clone()),
            pin_num: Some(tds_sensor.pin_num),
            calibration_value: tds_sensor.calibration_value,
            attenuation: tds_sensor.attenuation.clone(),
            calibration: tds_sensor.calibration.clone(),
            resolution: tds_sensor.resolution.clone(),
            temperature_sensor_id: tds_sensor.temperature_sensor_id,
            temperature_sensor_node_name: tds_sensor.temperature_sensor_node_name.clone(),
            static_temperature: tds_sensor.static_temperature,
            preferred_notification_target_ids: tds_sensor.preferred_notification_target_ids.clone(),
            suppress_notifications: tds_sensor.suppress_notifications,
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

    pub fn pin_num(&mut self, pin_num: u8) -> &mut Self {
        self.pin_num = Some(pin_num);
        self
    }

    pub fn calibration_value(&mut self, calibration_value: f32) -> &mut Self {
        self.calibration_value = Some(calibration_value);
        self
    }

    pub fn attenuation(&mut self, attenuation: Attenuation) -> &mut Self {
        self.attenuation = attenuation;
        self
    }

    pub fn calibration(&mut self, calibration: Calibration) -> &mut Self {
        self.calibration = calibration;
        self
    }

    pub fn resolution(&mut self, resolution: Resolution) -> &mut Self {
        self.resolution = resolution;
        self
    }

    pub fn temperature_sensor_id(&mut self, temperature_sensor_id: u16) -> &mut Self {
        self.temperature_sensor_id = Some(temperature_sensor_id);
        self
    }

    pub fn temperature_sensor_node_name(
        &mut self,
        temperature_sensor_node_name: String,
    ) -> &mut Self {
        self.temperature_sensor_node_name = Some(temperature_sensor_node_name);
        self
    }

    pub fn static_temperature(&mut self, static_temperature: f32) -> &mut Self {
        self.static_temperature = Some(static_temperature);
        self
    }

    pub fn preferred_notification_target_ids(
        &mut self,
        preferred_notification_target_ids: Vec<u8>,
    ) -> &mut Self {
        self.preferred_notification_target_ids = preferred_notification_target_ids;
        self
    }

    pub fn suppress_notifications(&mut self, suppress_notifications: bool) -> &mut Self {
        self.suppress_notifications = suppress_notifications;
        self
    }

    pub fn build(&mut self) -> TDSSensor {
        TDSSensor {
            id: self.id.unwrap_or_default(),
            name: self.name.clone().unwrap_or_default(),
            pin_num: self.pin_num.unwrap_or_default(),
            calibration_value: self.calibration_value,
            attenuation: self.attenuation.clone(),
            calibration: self.calibration.clone(),
            resolution: self.resolution.clone(),
            temperature_sensor_id: self.temperature_sensor_id,
            temperature_sensor_node_name: self.temperature_sensor_node_name.clone(),
            static_temperature: self.static_temperature,
            preferred_notification_target_ids: self.preferred_notification_target_ids.clone(),
            suppress_notifications: self.suppress_notifications,
        }
    }
}

/// A builder used to convert a [Demultiplexer] to a format to display its attributes in a view and vice versa.
#[derive(Clone)]
pub struct DemultiplexerBuilder {
    pub id: Option<u16>,
    pub name: Option<String>,
    pub select_pin_nums: Vec<u8>,
    pub en_pin_num: Option<u8>,
    pub sig_pin_num: Option<u8>,
}

impl DemultiplexerBuilder {
    pub fn new() -> Self {
        Self {
            id: None,
            name: None,
            select_pin_nums: Vec::new(),
            en_pin_num: None,
            sig_pin_num: None,
        }
    }

    pub fn from(demultiplexer: &Demultiplexer) -> Self {
        Self {
            id: Some(demultiplexer.id),
            name: Some(demultiplexer.name.clone()),
            select_pin_nums: demultiplexer.select_pin_nums.clone(),
            en_pin_num: demultiplexer.en_pin_num,
            sig_pin_num: Some(demultiplexer.sig_pin_num),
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

    pub fn select_pin_nums(&mut self, select_pin_nums: Vec<u8>) -> &mut Self {
        self.select_pin_nums = select_pin_nums;
        self
    }

    pub fn en_pin_num(&mut self, en_pin_num: Option<u8>) -> &mut Self {
        self.en_pin_num = en_pin_num;
        self
    }

    pub fn sig_pin_num(&mut self, sig_pin_num: u8) -> &mut Self {
        self.sig_pin_num = Some(sig_pin_num);
        self
    }

    pub fn build(&mut self) -> Demultiplexer {
        Demultiplexer {
            id: self.id.unwrap_or_default(),
            name: self.name.clone().unwrap_or_default(),
            select_pin_nums: self.select_pin_nums.clone(),
            en_pin_num: self.en_pin_num,
            sig_pin_num: self.sig_pin_num.unwrap_or_default(),
        }
    }
}

/// A builder used to convert an [AQLightMaster] to a format to display its attributes in a view and vice versa.
#[derive(Clone)]
pub struct AQLightMasterBuilder {
    pub id: Option<u16>,
    pub name: Option<String>,
    pub rx_pin: Option<u8>,
    pub tx_pin: Option<u8>,
    pub rs_485: Option<u8>,
    pub nodes: Vec<AQLightNode>,
    pub preferred_notification_target_ids: Vec<u8>,
    pub suppress_notifications: bool,
}

impl AQLightMasterBuilder {
    pub fn new() -> Self {
        Self {
            id: None,
            name: None,
            rx_pin: None,
            tx_pin: None,
            rs_485: None,
            nodes: Vec::new(),
            preferred_notification_target_ids: Vec::new(),
            suppress_notifications: false,
        }
    }

    pub fn from(aqlight_master: &AQLightMaster) -> Self {
        Self {
            id: Some(aqlight_master.id),
            name: Some(aqlight_master.name.clone()),
            rx_pin: Some(aqlight_master.rx),
            tx_pin: Some(aqlight_master.tx),
            rs_485: aqlight_master.rs_485.clone(),
            nodes: aqlight_master.nodes.clone(),
            preferred_notification_target_ids: aqlight_master
                .preferred_notification_target_ids
                .clone(),
            suppress_notifications: aqlight_master.suppress_notifications,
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

    pub fn rx_pin(&mut self, pin_num: u8) -> &mut Self {
        self.rx_pin = Some(pin_num);
        self
    }

    pub fn tx_pin(&mut self, pin_num: u8) -> &mut Self {
        self.tx_pin = Some(pin_num);
        self
    }

    pub fn rs_485_pin(&mut self, pin_num: Option<u8>) -> &mut Self {
        self.rs_485 = pin_num;
        self
    }

    pub fn preferred_notification_target_ids(
        &mut self,
        preferred_notification_target_ids: Vec<u8>,
    ) -> &mut Self {
        self.preferred_notification_target_ids = preferred_notification_target_ids;
        self
    }

    pub fn suppress_notifications(&mut self, suppress_notifications: bool) -> &mut Self {
        self.suppress_notifications = suppress_notifications;
        self
    }

    pub fn build(&mut self) -> AQLightMaster {
        AQLightMaster {
            id: self.id.unwrap_or_default(),
            name: self.name.clone().unwrap_or_default(),
            rx: self.rx_pin.unwrap_or_default(),
            tx: self.tx_pin.unwrap_or_default(),
            rs_485: self.rs_485.clone(),
            nodes: self.nodes.clone(),
            preferred_notification_target_ids: self.preferred_notification_target_ids.clone(),
            suppress_notifications: self.suppress_notifications,
        }
    }
}

#[derive(Clone, Debug)]
pub struct AQLightNodeBuilder {
    pub name: Option<String>,
    pub address: Option<u8>,
}

/// A builder used to convert an [AQLIghtNode] to a format to display its attributes in a view and vice versa.
impl AQLightNodeBuilder {
    pub fn new() -> Self {
        Self {
            name: None,
            address: None,
        }
    }

    pub fn from(node: &AQLightNode) -> Self {
        Self {
            name: Some(node.name.clone()),
            address: Some(node.address),
        }
    }

    pub fn name(&mut self, name: String) -> &mut Self {
        self.name = Some(name);
        self
    }

    pub fn address(&mut self, address: u8) -> &mut Self {
        self.address = Some(address);
        self
    }

    pub fn build(&mut self) -> AQLightNode {
        AQLightNode {
            name: self.name.clone().unwrap_or_default(),
            address: self.address.clone().unwrap(),
        }
    }
}

/// Returns the [AQLightNode] with the given `node_name` from the `aqlight_master` if present.
pub fn get_aqlight_node(node_name: &str, aqlight_master: &AQLightMaster) -> Option<AQLightNode> {
    aqlight_master
        .nodes
        .iter()
        .find(|node| node.name == node_name)
        .cloned()
}

/// Returns all GPIO pins occupied by any device. Those pins shall not be re-used for a demultiplexer.
/// * `device_config` The device configuration of the [ESP] currently being edited.
/// * `ignored_device_id` Id of a device whose pins shall not be part of the result.
pub fn get_pins_occupied_by_any_device(
    device_config: &Devices,
    ignored_device_id: Option<u16>,
) -> Vec<u8> {
    let mut occupied_pins: Vec<u8> = Vec::new();

    device_config
        .simple_pumps
        .iter()
        .filter(|pump| {
            if let Some(ignored_id) = ignored_device_id {
                pump.id != ignored_id
            } else {
                true
            }
        })
        .filter_map(|pump| pump.pin_num)
        .for_each(|pin| occupied_pins.push(pin));
    device_config
        .ds18b20
        .iter()
        .filter(|sensor| {
            if let Some(ignored_id) = ignored_device_id {
                sensor.id != ignored_id
            } else {
                true
            }
        })
        .map(|sensor| sensor.pin_num)
        .for_each(|pin| occupied_pins.push(pin));
    device_config
        .simple_sensors
        .iter()
        .filter(|sensor| {
            if let Some(ignored_id) = ignored_device_id {
                sensor.id != ignored_id
            } else {
                true
            }
        })
        .map(|sensor| sensor.pin_num)
        .for_each(|pin| occupied_pins.push(pin));
    device_config
        .tds_sensors
        .iter()
        .filter(|sensor| {
            if let Some(ignored_id) = ignored_device_id {
                sensor.id != ignored_id
            } else {
                true
            }
        })
        .map(|sensor| sensor.pin_num)
        .for_each(|pin| occupied_pins.push(pin));
    device_config
        .aqlight
        .iter()
        .filter(|aqlight| {
            if let Some(ignored_id) = ignored_device_id {
                aqlight.id != ignored_id
            } else {
                true
            }
        })
        .for_each(|aqlight| {
            occupied_pins.push(aqlight.rx);
            occupied_pins.push(aqlight.tx);
            if let Some(rs_485_pin) = aqlight.rs_485 {
                occupied_pins.push(rs_485_pin);
            }
        });
    for demux in device_config.demultiplexers.iter() {
        if let Some(ignored_id) = ignored_device_id {
            if demux.id == ignored_id {
                continue;
            }
        }

        let pins_of_demux = get_pins_occupied_by_demultiplexer(demux);
        occupied_pins.extend(pins_of_demux.iter());
    }

    occupied_pins
}

/// Struct containing information about occupied pin numbers of a [Demultiplexer] which is currently edited.
/// * `demux_id` The id of the [Demultipelxer] which is currently being edited.
/// * `en_pin_num` The enable pin of the [Demultipelxer].
/// * `sig_pin_num` The signal pin of the [Demultipelxer].
/// * `select_pins` The select pins of the [Demultipelxer].
/// * `additional_select_pin` The currently selected select pin which might not yet have been added to the list of select pins.
pub struct DemultiplexerPinConfig {
    pub demux_id: Option<u16>,
    pub en_pin_num: Signal<Option<u8>>,
    pub sig_pin_num: Signal<Option<u8>>,
    pub select_pins: Signal<Vec<u8>>,
    pub additional_select_pin: Signal<Option<u8>>,
}

/// Returns all GPIO pins occupied by devices which do not allow the pins to be re-used for other devices. Those include [Demultiplexer]s and [AQLightMaster]s.
/// * `device_config` The device configuration of the [ESP] currently being edited.
pub fn get_pins_occupied_by_blocking_devices(device_config: &Devices) -> Vec<u8> {
    let mut occupied_pins: Vec<u8> = Vec::new();

    device_config
        .demultiplexers
        .iter()
        .map(get_pins_occupied_by_demultiplexer)
        .for_each(|pins| occupied_pins.extend(pins.iter()));
    device_config.aqlight.iter().for_each(|aqlight| {
        occupied_pins.push(aqlight.rx);
        occupied_pins.push(aqlight.tx);
        if let Some(rs_485_pin) = aqlight.rs_485 {
            occupied_pins.push(rs_485_pin);
        }
    });

    occupied_pins
}

/// Returns all GPIO pin numbers occupied by the given [Demultiplexer].
fn get_pins_occupied_by_demultiplexer(demultiplexer: &Demultiplexer) -> Vec<u8> {
    let mut occupied_pins: Vec<u8> = Vec::new();
    if let Some(pin) = demultiplexer.en_pin_num {
        occupied_pins.push(pin);
    }
    occupied_pins.push(demultiplexer.sig_pin_num);
    occupied_pins.extend(demultiplexer.select_pin_nums.iter());
    occupied_pins
}

/// Returns the [DS18B20Master] with the given id from the `device_config`. If no such master exists, [None] is returned.
pub fn get_ds18b20_master(temp_sensor_id: &str, device_config: &Devices) -> Option<DS18B20Master> {
    let sensor_id_u16 = temp_sensor_id.parse::<u16>().ok()?;
    device_config
        .ds18b20
        .iter()
        .find(|sensor| sensor.id == sensor_id_u16)
        .cloned()
}

/// Returns the [AQLightMaster] with the given id from the `device_config`. If no such master exists, [None] is returned.
pub fn get_aqlight_master(
    aqlight_master_id: &str,
    device_config: &Devices,
) -> Option<AQLightMaster> {
    let sensor_id_u16 = aqlight_master_id.parse::<u16>().ok()?;
    device_config
        .aqlight
        .iter()
        .find(|master| master.id == sensor_id_u16)
        .cloned()
}

/// Adds the given [DS18B20Master] to the given ESP. If `old_id` is provided, the master with this id is replaced by the new one.
pub fn replace_ds18b20_master(
    esp_id: &str,
    ds18b20_master: DS18B20Master,
    old_id: Option<u16>,
    signal: &mut Signal<HashMap<String, Devices>>,
) {
    let mut device_config = get_device_config_or_default(esp_id, signal);

    if let Some(id) = old_id {
        let old_sensor_index = device_config
            .ds18b20
            .iter()
            .position(|sensor| sensor.id == id);
        if let Some(idx) = old_sensor_index {
            device_config.ds18b20.remove(idx);
        }
    }

    device_config.ds18b20.push(ds18b20_master);
    save_device_config(esp_id, &device_config, signal);
}

/// Remove the DS18B20 node with the given name from the master in the configuration of the given ESP.
/// Returns the updated [DS18B20Master].
pub fn remove_ds18b20_node(
    esp_id: &str,
    mut ds18b20_master: DS18B20Master,
    node_name: String,
    signal: &mut Signal<HashMap<String, Devices>>,
) -> DS18B20Master {
    dioxus::logger::tracing::info!("Remove node: {:?}", node_name);
    let old_node_idx = ds18b20_master
        .nodes
        .iter()
        .position(|node| node.name == node_name);
    if let Some(idx) = old_node_idx {
        ds18b20_master.nodes.remove(idx);
        replace_ds18b20_master(
            esp_id,
            ds18b20_master.clone(),
            Some(ds18b20_master.id),
            signal,
        );
    }
    ds18b20_master
}

/// Remove the AQLight node with the given name from the master in the configuration of the given ESP.
/// Returns the updated [AQLightMaster].
pub fn remove_aqlight_node(
    esp_id: &str,
    mut aqlight_master: AQLightMaster,
    node_name: String,
    signal: &mut Signal<HashMap<String, Devices>>,
) -> AQLightMaster {
    dioxus::logger::tracing::info!("Remove node: {:?}", node_name);
    let old_node_idx = aqlight_master
        .nodes
        .iter()
        .position(|node| node.name == node_name);
    if let Some(idx) = old_node_idx {
        aqlight_master.nodes.remove(idx);
        replace_aqlight_master(
            esp_id,
            aqlight_master.clone(),
            Some(aqlight_master.id),
            signal,
        );
    }
    aqlight_master
}

/// Adds the given [AQLightMaster] to the given ESP. If `old_id` is provided, the master with this id is replaced by the new one.
pub fn replace_aqlight_master(
    esp_id: &str,
    aqlight_master: AQLightMaster,
    old_id: Option<u16>,
    signal: &mut Signal<HashMap<String, Devices>>,
) {
    let mut device_config = get_device_config_or_default(esp_id, signal);

    if let Some(id) = old_id {
        let old_master_index = device_config
            .aqlight
            .iter()
            .position(|master| master.id == id);
        if let Some(idx) = old_master_index {
            device_config.aqlight.remove(idx);
        }
    }

    device_config.aqlight.push(aqlight_master);
    save_device_config(esp_id, &device_config, signal);
}

/// Adds the given [AQLightNode] to the master with the given id.
/// If an `old_node_name` is specified this node is replaced by the new one.
pub fn replace_aqlight_node(
    esp_id: &str,
    mut aqlight_master: AQLightMaster,
    old_node_name: Option<String>,
    new_node: AQLightNode,
    devices_signal: &mut Signal<HashMap<String, Devices>>,
) {
    let master_id = aqlight_master.id;
    if let Some(old_name) = old_node_name {
        aqlight_master = remove_aqlight_node(esp_id, aqlight_master, old_name, devices_signal);
    }
    aqlight_master.nodes.push(new_node);
    replace_aqlight_master(esp_id, aqlight_master, Some(master_id), devices_signal)
}

/// Returns the [TDSSensor] with the given id from the `device_config`. If no such sensor exists, [None] is returned.
pub fn get_tds_sensor(tds_sensor_id: &str, device_config: &Devices) -> Option<TDSSensor> {
    let sensor_id_u16 = tds_sensor_id.parse::<u16>().ok()?;
    device_config
        .tds_sensors
        .iter()
        .find(|sensor| sensor.id == sensor_id_u16)
        .cloned()
}

/// Returns a [Vec] containing all ids assigned to devices in the given configuration.
pub fn get_existing_device_ids(devices: &Devices) -> Vec<u16> {
    let mut existing_ids: Vec<u16> = Vec::new();
    devices
        .simple_pumps
        .iter()
        .for_each(|pump| existing_ids.push(pump.id));
    devices
        .ds18b20
        .iter()
        .for_each(|sensor| existing_ids.push(sensor.id));
    devices
        .demultiplexers
        .iter()
        .for_each(|demux| existing_ids.push(demux.id));
    devices
        .simple_sensors
        .iter()
        .for_each(|sensor| existing_ids.push(sensor.id));
    devices
        .tds_sensors
        .iter()
        .for_each(|sensor| existing_ids.push(sensor.id));
    devices
        .aqlight
        .iter()
        .for_each(|aqlight| existing_ids.push(aqlight.id));
    existing_ids
}

/// Changes all devices in the configuration stored for the given `esp_id` to use the modbus as specified by the pin triple (rx, tx, rs_485)
pub fn ensure_consistent_modbus(
    esp_id: &str,
    mut device_configs_signal: Signal<HashMap<String, Devices>>,
    rx: u8,
    tx: u8,
    rs_485: Option<u8>,
) {
    device_configs_signal()
        .get(esp_id)
        .map(|config| config.aqlight.clone())
        .iter_mut()
        .flatten()
        .map(|aqlight_master| {
            aqlight_master.rx = rx;
            aqlight_master.tx = tx;
            aqlight_master.rs_485 = rs_485;
            aqlight_master
        })
        .for_each(|aqlight_master| {
            replace_aqlight_master(
                esp_id,
                aqlight_master.clone(),
                Some(aqlight_master.id),
                &mut device_configs_signal,
            )
        });
}
