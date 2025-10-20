//! This module contains components used to edit [Action]s related to an AQLight.

use crate::backend::persistency::device_config::{
    get_aqlight_master, get_device_config_or_default, get_device_configs_from_context,
};
use crate::components::commons::RangeSlider;
use crate::components::{NotificationTargetsCheckboxSelect, NO_TARGET_DEVICE_SELECTED};
use aqlib::schemas::devices::aqlight::{AQLightLedGroup, AQLightMode};
use aqlib::schemas::devices::Devices;
use dioxus::prelude::*;
use dioxus::signals::Signal;
use num_traits::Num;
use rust_i18n::t;
use std::str::FromStr;
use std::u8;
use strum::IntoEnumIterator;

const COLOR_CHANNEL_MIN: u8 = 0;
const COLOR_CHANNEL_MAX: u8 = 255;

/// Returns a [Vec] containing tuples of (name, id) for all [AQLightMaster]s available in the given [Devices].
pub fn get_identifiers_of_aqlight_masters(devices: &Devices) -> Vec<(String, u16)> {
    let mut master_names_and_ids: Vec<(String, u16)> = Vec::new();
    devices
        .aqlight
        .iter()
        .for_each(|aqlight| master_names_and_ids.push((aqlight.name.clone(), aqlight.id)));
    master_names_and_ids
}

/// Renders a select which allows selecting an [AQLightLedGroup].
/// * `selected_group` [Signal] which contains the initial LED group. It is also used to retrieve the newly selected one.
#[component]
pub fn LedGroupSelect(selected_group: Signal<AQLightLedGroup>) -> Element {
    let initially_selected_group = selected_group();

    rsx! {
        label { class: "input-label", {t!("AQLightAction_LedGroup")} }
        select {
            onchange: move |event| {
                let group = event.parsed::<AQLightLedGroup>().unwrap_or_default();
                selected_group.set(group);
            },
            "data-testid": "select-aqlight-led-group",
            {
                AQLightLedGroup::iter()
                    .map(|group| {
                        let group_identifier = group.to_string();
                        let group_label = get_aqlight_led_group_label(group);
                        rsx! {
                            option {
                                key: "{group_identifier}",
                                value: "{group_identifier}",
                                initial_selected: "{initially_selected_group.to_string() == group_identifier}",
                                "data-testid": "option-aqlight-led-group-".to_owned() + &group_identifier,
                                "{group_label}"
                            }
                        }
                    })
            }
        }
    }
}

fn get_aqlight_led_group_label(group: AQLightLedGroup) -> String {
    match group {
        AQLightLedGroup::White => t!("AQLightAction_LedGroupWhite").to_string(),
        AQLightLedGroup::Blue => t!("AQLightAction_LedGroupBlue").to_string(),
        AQLightLedGroup::Red => t!("AQLightAction_LedGroupRed").to_string(),
        AQLightLedGroup::RGB => t!("AQLightAction_LedGroupRGB").to_string(),
        AQLightLedGroup::All => t!("AQLightAction_LedGroupAll").to_string(),
    }
}

/// Renders a select which allows selecting an [AQLightMode].
/// * `selected_mode` [Signal] which contains the initial mode. It is also used to retrieve the newly selected one.
#[component]
pub fn AQLightModeSelect(selected_mode: Signal<AQLightMode>) -> Element {
    let initially_selected_mode = selected_mode();

    rsx! {
        label { class: "input-label", {t!("AQLightAction_Mode")} }
        select {
            onchange: move |event| {
                let group = event.parsed::<AQLightMode>().unwrap_or_default();
                selected_mode.set(group);
            },
            "data-testid": "select-aqlight-mode",
            {
                AQLightMode::iter()
                    .map(|mode| {
                        let mode_identifier = mode.to_string();
                        let mode_label = get_aqlight_mode_label(mode);
                        rsx! {
                            option {
                                key: "{mode_identifier}",
                                value: "{mode_identifier}",
                                initial_selected: "{initially_selected_mode.to_string() == mode_identifier}",
                                "data-testid": "option-aqlight-mode-".to_owned() + &mode_identifier,
                                "{mode_label}"
                            }
                        }
                    })
            }
        }
    }
}

fn get_aqlight_mode_label(mode: AQLightMode) -> String {
    match mode {
        AQLightMode::On => t!("AQLightAction_ModeOn").to_string(),
        AQLightMode::Off => t!("AQLightAction_ModeOff").to_string(),
    }
}

/// Renders a select which allows selecting a node of a [AQLightMaster].
/// * `esp_id` The id of the ESP the node belongs to.
/// * `device_id` The id of the [AQLightMaster] whose nodes shall be selectable.
/// * `selected_node_address` [Signal] which contains the address of the initialls selected node. It is also used to retrieve the newly selected one.
#[component]
pub fn AQLightNodeSelect(
    esp_id: String,
    device_id: Option<u16>,
    selected_node_address: Signal<Option<u8>>,
) -> Element {
    let initially_selected_node = selected_node_address().unwrap_or_default();
    let aqlight_master_id = device_id.unwrap_or(NO_TARGET_DEVICE_SELECTED);

    let device_configs_signal = get_device_configs_from_context();
    let device_config = get_device_config_or_default(&esp_id, &device_configs_signal);
    let nodes = get_identifiers_of_aqlight_nodes(&device_config, aqlight_master_id);

    // Unset node if the selected node no longer exists
    let node_addresses: Vec<u8> = nodes
        .clone()
        .into_iter()
        .map(|(_name, address)| address)
        .collect();
    use_effect(move || {
        let current_node = selected_node_address.peek().clone();
        if let Some(node_address) = current_node {
            if !node_addresses.contains(&node_address) {
                dioxus::logger::tracing::info!("Unset node address");
                selected_node_address.set(None);
            }
        }
    });

    rsx! {
        label { class: "input-label", {t!("AQLightAction_AQLightNode")} }
        select {
            onchange: move |event| {
                let address = event.parsed::<u8>().unwrap_or(0);
                dioxus::logger::tracing::info!("Address: {:?}", address);
                if address == 0 {
                    selected_node_address.set(None);
                } else {
                    selected_node_address.set(Some(address));
                }
            },
            "data-testid": "select-aqlight-node",
            option {
                key: "",
                value: "",
                "data-testid": "option-aqlight-node-none-selected",
                {t!("AQLightAction_SelectAQLightNode")}
            }
            {
                nodes
                    .iter()
                    .map(|(name, address)| {
                        let node_label = get_aqlight_node_label(name, *address);
                        rsx! {
                            option {
                                key: "{address}",
                                value: "{address}",
                                initial_selected: "{initially_selected_node == *address}",
                                "{node_label}"
                            }
                        }
                    })
            }
        }
    }
}

/// Returns a [Vec] containing tuples of (name, address) for all [AQLightNode]s available for the given [AQLightMaster].
fn get_identifiers_of_aqlight_nodes(devices: &Devices, master_id: u16) -> Vec<(String, u8)> {
    let mut node_names_and_addresses: Vec<(String, u8)> = Vec::new();
    if let Some(master) = get_aqlight_master(&master_id.to_string(), devices) {
        master
            .nodes
            .iter()
            .for_each(|node| node_names_and_addresses.push((node.name.clone(), node.address)));
    }
    node_names_and_addresses
}

fn get_aqlight_node_label(name: &str, address: u8) -> String {
    t!("AQLightAction_NodeLabel", name = name, address = address).to_string()
}

/// Render input fields specific to [ActionType::DS18B20NotifyTemperatureAction].
/// * `esp_id` The id of the ESP DS18B20 master belongs to.
/// * `action_target_id` The id of the [DS18B20Master] which shall be used.
/// * `aqlight_node` [Signal] which contains the initial AQLight node address. It is also used to retrieve the newly selected one.
/// * `led_group` [Signal] which contains the initial LED group. It is also used to retrieve the newly selected one.
/// * `mode` [Signal] which contains the initial mode. It is also used to retrieve the newly selected one.
#[component]
pub fn AQLightSetModeActionInput(
    esp_id: String,
    action_target_id: Option<u16>,
    aqlight_node: Signal<Option<u8>>,
    led_group: Signal<AQLightLedGroup>,
    mode: Signal<AQLightMode>,
) -> Element {
    rsx! {
        AQLightNodeSelect {
            esp_id: esp_id.clone(),
            device_id: action_target_id,
            selected_node_address: aqlight_node,
        }
        LedGroupSelect { selected_group: led_group }
        AQLightModeSelect { selected_mode: mode }
    }
}

/// Render input fields specific to [ActionType::DS18B20NotifyTemperatureAction].
/// * `esp_id` The id of the ESP the AQLight master belongs to.
/// * `action_target_id` The id of the [AQLightMaster] which shall be used.
/// * `aqlight_node` [Signal] which contains the initial AQLight node address. It is also used to retrieve the newly selected one.
/// * `notification_target_ids` [Signal] which contains the initial notification target ids to be notified. It is also used to retrieve the newly selected ones.
#[component]
pub fn AQLightNotifyInputRegistersActionInput(
    esp_id: String,
    action_target_id: Option<u16>,
    aqlight_node: Signal<Option<u8>>,
    notification_target_ids: Signal<Vec<u8>>,
) -> Element {
    rsx! {
        AQLightNodeSelect {
            esp_id: esp_id.clone(),
            device_id: action_target_id,
            selected_node_address: aqlight_node,
        }
        label { class: "input-label", {t!("EditAction_NotificationTargets")} }
        NotificationTargetsCheckboxSelect { esp_id, selected_targets: notification_target_ids }
    }
}

/// Renders a color picker which returns the color in hex format.
/// * `color` [Signal] containing the hex string of the initially selected color. Contains the new color after the user changes it.
#[component]
pub fn ColorPickerHex(color: Signal<String>) -> Element {
    rsx! {
        input {
            class: "color-picker",
            r#type: "color",
            value: color(),
            oninput: move |event| {
                let new_hex_string = event.value();
                dioxus::logger::tracing::info!("{:?}", new_hex_string.clone());
                color.set(new_hex_string);
            },
        }
    }
}

/// Renders a slider which allows selecting the value for an RGB color channel (0-255).
/// * `value` [Signal] containing the currently selected value.
#[component]
pub fn ColorChannelSlider(value: Signal<u8>) -> Element {
    rsx! {
        RangeSlider { value, min: COLOR_CHANNEL_MIN, max: COLOR_CHANNEL_MAX }
    }
}
/// Render input fields specific to [ActionType::DS18B20NotifyTemperatureAction].
/// * `esp_id` The id of the ESP the AQLight master belongs to.
/// * `action_target_id` The id of the [AQLightMaster] which shall be used.
/// * `aqlight_node` [Signal] which contains the initial AQLight node address. It is also used to retrieve the newly selected one.
/// * `notification_target_ids` [Signal] which contains the initial notification target ids to be notified. It is also used to retrieve the newly selected ones.
#[component]
pub fn AQLightSetDutyActionInput(
    esp_id: String,
    action_target_id: Option<u16>,
    aqlight_node: Signal<Option<u8>>,
    led_group: Signal<AQLightLedGroup>,
    rgb_duty: Signal<String>,
    white_duty: Signal<u8>,
    red_duty: Signal<u8>,
    green_duty: Signal<u8>,
    blue_duty: Signal<u8>,
) -> Element {
    rsx! {
        AQLightNodeSelect {
            esp_id: esp_id.clone(),
            device_id: action_target_id,
            selected_node_address: aqlight_node,
        }
        LedGroupSelect { selected_group: led_group }
        ColorPickerHex { color: rgb_duty }
        ColorChannelSlider { value: white_duty }
    }
}
