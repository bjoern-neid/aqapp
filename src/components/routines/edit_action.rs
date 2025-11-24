//! This module contains components used to edit an [Action].

use crate::backend::error_handling::InternalError;
use crate::backend::persistency::device_config::{
    get_device_config_or_default, get_device_configs_from_context, get_ds18b20_master,
};
use crate::backend::persistency::routine::validate_action;
use crate::components::input_validation::{
    ValidatedNumberInput, ValidatedNumberInputParameters, ValidatedTextInput,
    ValidatedTextInputParameters,
};
use crate::components::persistency::{AquariumHintParameters, AquariumHints};
use crate::components::{
    AQLightNotifyInputRegistersActionInput, AQLightSetDutyActionInput, AQLightSetModeActionInput,
    COLOR_CHANNEL_MAX, EventInput, NotificationTargetsCheckboxSelect, extract_rgb_hex_string,
    get_identifiers_of_aqlight_masters, hex_to_rgb,
};
use aqlib::schemas::action::Action;
use aqlib::schemas::action::action_type::ActionType;
use aqlib::schemas::devices::Devices;
use aqlib::schemas::event::Event;
use aqlib::schemas::event::event_type::EventType;
use aqlib::schemas::notification::severity_level::SeverityLevel;
use aqlib::units::Milliliter;
use dioxus::prelude::*;
use rust_i18n::t;
use strum::IntoEnumIterator;
use strum_macros::{Display, EnumIter, EnumString};

pub const NO_TARGET_DEVICE_SELECTED: u16 = u16::MAX;

/// Renders input fields  to edit the given [Action]. They are dynamically rendered based on [`Action::action_type`] .
/// * `action_to_edit` The action which shall be edited.
/// * `valid_action_signal` [Signal] containing the edited [Action] if it is valid. Shall be set to [None] before being used as input here.
/// * `esp_id` The id of the [Esp] on which the action will be run.
/// * `errors_signal` Signal which is used by parent view to display error messages.
/// * `submit_label` Label to use for the submit button which validates the input fields and sets `valid_action_signal` accordingly.
/// * `is_parallel_action` Visualizes a parallel action container if set to [true].
#[component]
pub fn EditActionInput(
    action_to_edit: Action,
    valid_action_signal: Signal<Option<Action>>,
    esp_id: String,
    errors_signal: Signal<Vec<String>>,
    is_parallel_action: bool,
) -> Element {
    let action_to_edit_clone = action_to_edit.clone();
    let new_action_type = use_signal(|| action_to_edit.action_type);
    let new_action_target = use_signal(|| action_to_edit.action_target_id);
    let new_simple_pump_amount_action_amount =
        use_signal(|| action_to_edit.simple_pump_amount_action_amount);
    let new_ds18b20_notify_temperature_action_node_name =
        use_signal(|| action_to_edit.ds18b20_notify_temperature_action_node_name);
    let new_notification_target_ids = use_signal(|| action_to_edit.notification_target_ids);
    let new_notify_action_message = use_signal(|| action_to_edit.notify_action_message);
    let new_notify_action_severity_level = use_signal(|| {
        action_to_edit
            .notify_action_severity_level
            .unwrap_or(SeverityLevelWrapper::default().into())
    });
    let new_notify_action_source = use_signal(|| action_to_edit.notify_action_source);
    let new_simple_pump_until_event_action_event =
        use_signal(|| action_to_edit.simple_pump_until_event_action_event);
    let new_aqlight_node_address = use_signal(|| action_to_edit.aqlight_action_node_address);
    let new_aqlight_led_group =
        use_signal(|| action_to_edit.aqlight_action_led_group.unwrap_or_default());
    let new_aqlight_mode = use_signal(|| {
        action_to_edit
            .aqlight_set_mode_action_mode
            .unwrap_or_default()
    });
    let new_aqlight_white_duty = use_signal(|| {
        action_to_edit
            .aqlight_set_duty_action_white_duty
            .unwrap_or(COLOR_CHANNEL_MAX)
    });
    let new_aqlight_red_duty = use_signal(|| {
        action_to_edit
            .aqlight_set_duty_action_red_duty
            .unwrap_or(COLOR_CHANNEL_MAX)
    });
    let new_aqlight_blue_duty = use_signal(|| {
        action_to_edit
            .aqlight_set_duty_action_blue_duty
            .unwrap_or(COLOR_CHANNEL_MAX)
    });
    let new_aqlight_rgb_duty = use_signal(|| extract_rgb_hex_string(&action_to_edit_clone));

    let event_validation_errors: Signal<Vec<String>> = use_signal(|| Vec::new());

    let create_action = move || {
        let mut action = Action::default();
        action.action_type = new_action_type();
        if new_action_type() != ActionType::NotifyAction {
            action.action_target_id = new_action_target();
        }

        match new_action_type() {
            ActionType::SimplePumpAmountAction => {
                action.simple_pump_amount_action_amount = new_simple_pump_amount_action_amount();
            }
            ActionType::DS18B20NotifyTemperatureAction => {
                action.ds18b20_notify_temperature_action_node_name =
                    new_ds18b20_notify_temperature_action_node_name();
                action.notification_target_ids = new_notification_target_ids();
            }
            ActionType::NotifyAction => {
                action.notify_action_message = new_notify_action_message();
                action.notify_action_severity_level = Some(new_notify_action_severity_level());
                action.notify_action_source = new_notify_action_source();
                action.notification_target_ids = new_notification_target_ids();
            }
            // Only available in nodes view
            ActionType::DS18B20SearchNodesAction => {}
            ActionType::SimplePumpUntilEventAction => {
                action.simple_pump_until_event_action_event =
                    new_simple_pump_until_event_action_event();
            }
            ActionType::TDSSensorNotifyValueAction => {
                action.notification_target_ids = new_notification_target_ids();
            }
            // Only available in calibration view
            ActionType::TDSSensorCalibrationAction => {}
            // Only available in change node address view
            ActionType::AQLightSetNodeAddressAction => {}
            ActionType::AQLightSetModeAction => {
                action.aqlight_action_node_address = new_aqlight_node_address();
                action.aqlight_action_led_group = Some(new_aqlight_led_group());
                action.aqlight_set_mode_action_mode = Some(new_aqlight_mode())
            }
            ActionType::AQLightSetDutyAction => {
                action.aqlight_action_node_address = new_aqlight_node_address();
                action.aqlight_action_led_group = Some(new_aqlight_led_group());
                action.aqlight_set_duty_action_white_duty = Some(new_aqlight_white_duty());
                action.aqlight_set_duty_action_red_duty = Some(new_aqlight_red_duty());
                action.aqlight_set_duty_action_blue_duty = Some(new_aqlight_blue_duty());
                let (r, g, b) = hex_to_rgb(&new_aqlight_rgb_duty());
                action.aqlight_set_duty_action_rgb_red_duty = Some(r);
                action.aqlight_set_duty_action_rgb_green_duty = Some(g);
                action.aqlight_set_duty_action_rgb_blue_duty = Some(b);
            }
            ActionType::AQLightNotifyInputRegistersAction => {
                action.aqlight_action_node_address = new_aqlight_node_address();
                action.notification_target_ids = new_notification_target_ids()
            }
        }
        action
    };

    let mut validate_action = move |action: &Action| {
        let mut validation_errors = validate_action(action);
        validation_errors.extend(event_validation_errors());
        errors_signal.set(validation_errors.clone());
        validation_errors.is_empty()
    };

    let mut submit_action = move || {
        let action = create_action();
        match validate_action(&action) {
            true => valid_action_signal.set(Some(action)),
            false => valid_action_signal.set(None),
        }
    };

    // Update valid action signal on change of inputs
    use_effect(move || {
        submit_action();
    });

    rsx! {
        div {
            class: {
                match is_parallel_action {
                    true => "",
                    false => "bordered-container bordered-container-primary",
                }
            },
            div { class: "nested-form",
                ActionTypeSelect { action_type_signal: new_action_type }
                if new_action_type() != ActionType::NotifyAction {
                    TargetDeviceSelect {
                        esp_id: esp_id.clone(),
                        device_type: new_action_type().into(),
                        selected_device_id: new_action_target,
                        errors_signal,
                        label: t!("EditRoutine_TargetDevice").to_string(),
                    }
                }
                match new_action_type() {
                    ActionType::SimplePumpAmountAction => {
                        rsx! {
                            SimplePumpAmountActionInput {
                                amount_milliliters: new_simple_pump_amount_action_amount,
                                esp_id: esp_id.clone(),
                            }
                        }
                    }
                    ActionType::DS18B20NotifyTemperatureAction => {
                        rsx! {
                            DS18B20NotifyTemperatureActionInput {
                                esp_id: esp_id.clone(),
                                action_target_id: new_action_target(),
                                ds18b20_node: new_ds18b20_notify_temperature_action_node_name,
                                notification_target_ids: new_notification_target_ids,
                            }
                        }
                    }
                    ActionType::DS18B20SearchNodesAction => rsx! {},
                    ActionType::NotifyAction => rsx! {
                        NotifyActionInput {
                            esp_id: esp_id.clone(),
                            message: new_notify_action_message,
                            severity_level: new_notify_action_severity_level,
                            source: new_notify_action_source,
                            notification_target_ids: new_notification_target_ids,
                        }
                    },
                    ActionType::SimplePumpUntilEventAction => rsx! {
                        SimplePumpUntilEventActionInput {
                            event_signal: new_simple_pump_until_event_action_event,
                            esp_id: esp_id.clone(),
                            errors_signal: event_validation_errors,
                        }
                    },
                    ActionType::TDSSensorNotifyValueAction => rsx! {
                        TDSSensorNotifyValueActionInput { esp_id, notification_target_ids: new_notification_target_ids }
                    },
                    ActionType::TDSSensorCalibrationAction => rsx! {},
                    ActionType::AQLightSetNodeAddressAction => rsx! {},
                    ActionType::AQLightSetModeAction => rsx! {
                        AQLightSetModeActionInput {
                            esp_id: esp_id.clone(),
                            action_target_id: new_action_target(),
                            aqlight_node: new_aqlight_node_address,
                            led_group: new_aqlight_led_group,
                            mode: new_aqlight_mode,
                        }
                    },
                    ActionType::AQLightSetDutyAction => rsx! {
                        AQLightSetDutyActionInput {
                            esp_id: esp_id.clone(),
                            action_target_id: new_action_target(),
                            aqlight_node: new_aqlight_node_address,
                            led_group: new_aqlight_led_group,
                            white_duty: new_aqlight_white_duty,
                            red_duty: new_aqlight_red_duty,
                            blue_duty: new_aqlight_blue_duty,
                            rgb_duty: new_aqlight_rgb_duty,
                        }
                    },
                    ActionType::AQLightNotifyInputRegistersAction => {
                        rsx! {
                            AQLightNotifyInputRegistersActionInput {
                                esp_id: esp_id.clone(),
                                action_target_id: new_action_target(),
                                aqlight_node: new_aqlight_node_address,
                                notification_target_ids: new_notification_target_ids,
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Render a select which allows selecting an [ActionType].
#[component]
fn ActionTypeSelect(action_type_signal: Signal<ActionType>) -> Element {
    let initially_selected_type: ActionTypeWrapper =
        action_type_signal().try_into().unwrap_or_default();

    rsx! {
        label { class: "input-label", {t!("EditRoutine_ActionType")} }
        select {
            onchange: move |event| {
                let selected_type = event.parsed::<ActionTypeWrapper>().unwrap_or_default();
                action_type_signal.set(selected_type.into());
            },
            "data-testid": "select-action-type",
            {
                let mut action_types_sorted: Vec<ActionTypeWrapper> = ActionTypeWrapper::iter()
                    .collect();
                action_types_sorted.sort_by_key(|action_type| action_type.to_string());
                action_types_sorted
                    .into_iter()
                    .map(|type_wrapper| {
                        let type_identifier = type_wrapper.to_string();
                        let type_label = type_wrapper.get_label();
                        rsx! {
                            option {
                                key: "{type_wrapper}",
                                value: "{type_wrapper}",
                                initial_selected: "{initially_selected_type == type_wrapper}",
                                "data-testid": "option-action-type-".to_owned() + &type_identifier,
                                "{type_label}"
                            }
                        }
                    })
            }
        }
    }
}

/// Renders a select which allows selecting a device of the given type.
/// * `esp_id` The id of the ESP whose devices shall be considered
/// * `device_type` The [DeviceType] for which to list compatible devices
/// * `selected_device_id` [Signal] which contains the id of the initially selected device. It is also used to retrieve the newly selected one.
/// * `errors_signal` [Signal] used to show errors in the parent view
#[component]
pub fn TargetDeviceSelect(
    esp_id: String,
    device_type: DeviceType,
    selected_device_id: Signal<Option<u16>>,
    errors_signal: Signal<Vec<String>>,
    label: String,
) -> Element {
    let initially_selected_target_id = selected_device_id().unwrap_or(NO_TARGET_DEVICE_SELECTED);

    let device_configs_signal = get_device_configs_from_context();
    let device_config = get_device_config_or_default(&esp_id, &device_configs_signal);

    let allowed_devices = get_allowed_device_identifiers(device_type, &device_config);
    let allowed_devices_clone = allowed_devices.clone();
    dioxus::logger::tracing::info!("{:?}", allowed_devices.clone());

    // Unset action target if it no longer exists
    let mut unset_invalid_target = use_effect(move || {
        dioxus::logger::tracing::info!("Inside unset target device");
        let allowed_device_ids: Vec<u16> =
            allowed_devices_clone.iter().map(|(_, id)| *id).collect();
        let current_action_target = *selected_device_id.peek();
        if let Some(action_target) = current_action_target
            && !allowed_device_ids.contains(&action_target)
        {
            dioxus::logger::tracing::info!("Unset target device");
            selected_device_id.set(None);
        }
    });
    // Check validity of selected target on every render since device_type can change
    unset_invalid_target.mark_dirty();

    rsx! {
        label { class: "input-label", {label} }
        select {
            value: selected_device_id().unwrap_or(NO_TARGET_DEVICE_SELECTED),
            onchange: move |event| {
                let selected_id = event.parsed::<u16>().ok();
                match selected_id {
                    Some(NO_TARGET_DEVICE_SELECTED) => selected_device_id.set(None),
                    valid_value => selected_device_id.set(valid_value),
                }
            },
            "data-testid": "select-target-device",
            option {
                value: "{NO_TARGET_DEVICE_SELECTED}",
                "data-testid": "option-no-target-device-selected",
                {t!("EditRoutine_SelectActionTarget")}
            }
            {
                allowed_devices
                    .iter()
                    .map(|(name, id)| {
                        let device_label = format!("{name} ({id})");
                        rsx! {
                            option {
                                value: "{id}",
                                initial_selected: "{initially_selected_target_id == *id}",
                                "data-testid": "option-target-device".to_owned() + &device_label,
                                "{device_label}"
                            }
                        }
                    })
            }
        }
    }
}

/// Descriptor for the type of a connected device.
#[derive(Clone, Copy, PartialEq)]
pub enum DeviceType {
    SimplePump,
    DS18B20Master,
    SimpleSensor,
    TDSSensor,
    AQLight,
    Undefined,
}

impl From<ActionType> for DeviceType {
    fn from(value: ActionType) -> Self {
        match value {
            ActionType::SimplePumpAmountAction => DeviceType::SimplePump,
            ActionType::SimplePumpUntilEventAction => DeviceType::SimplePump,
            ActionType::DS18B20NotifyTemperatureAction => DeviceType::DS18B20Master,
            ActionType::DS18B20SearchNodesAction => DeviceType::DS18B20Master,
            ActionType::TDSSensorNotifyValueAction => DeviceType::TDSSensor,
            ActionType::TDSSensorCalibrationAction => DeviceType::TDSSensor,
            ActionType::NotifyAction => DeviceType::Undefined,
            ActionType::AQLightSetNodeAddressAction => DeviceType::AQLight,
            ActionType::AQLightSetModeAction => DeviceType::AQLight,
            ActionType::AQLightSetDutyAction => DeviceType::AQLight,
            ActionType::AQLightNotifyInputRegistersAction => DeviceType::AQLight,
        }
    }
}

impl From<EventType> for DeviceType {
    fn from(value: EventType) -> Self {
        match value {
            EventType::AndEvent => DeviceType::Undefined,
            EventType::OrEvent => DeviceType::Undefined,
            EventType::NotEvent => DeviceType::Undefined,
            EventType::ClockEvent => DeviceType::Undefined,
            EventType::SimpleSensorHighEvent => DeviceType::SimpleSensor,
            EventType::SimpleSensorLowEvent => DeviceType::SimpleSensor,
            EventType::DS18B20TemperatureEvent => DeviceType::DS18B20Master,
            EventType::TDSSensorValueEvent => DeviceType::TDSSensor,
        }
    }
}

/// Returns a [Vec] containing tuples of (name, id) for all devices which are of the given [DeviceType].
/// Only devices from the given [Devices] are considered.
fn get_allowed_device_identifiers(
    device_type: DeviceType,
    devices: &Devices,
) -> Vec<(String, u16)> {
    match device_type {
        DeviceType::SimplePump => get_identifiers_of_simple_pumps(devices),
        DeviceType::DS18B20Master => get_identifiers_of_ds18b20_masters(devices),
        DeviceType::SimpleSensor => get_identifiers_of_simple_sensors(devices),
        DeviceType::TDSSensor => get_identifiers_of_tds_sensors(devices),
        DeviceType::AQLight => get_identifiers_of_aqlight_masters(devices),
        _ => Vec::new(),
    }
}

/// Returns a [Vec] containing tuples of (name, id) for all SimplePumps available in the given [Devices].
fn get_identifiers_of_simple_pumps(devices: &Devices) -> Vec<(String, u16)> {
    let mut pump_names_and_ids: Vec<(String, u16)> = Vec::new();
    devices
        .simple_pumps
        .iter()
        .for_each(|pump| pump_names_and_ids.push((pump.name.clone(), pump.id)));
    pump_names_and_ids
}

/// Returns a [Vec] containing tuples of (name, id) for all DS18B20 masters available in the given [Devices].
fn get_identifiers_of_ds18b20_masters(devices: &Devices) -> Vec<(String, u16)> {
    let mut master_names_and_ids: Vec<(String, u16)> = Vec::new();
    devices
        .ds18b20
        .iter()
        .for_each(|master| master_names_and_ids.push((master.name.clone(), master.id)));
    master_names_and_ids
}

/// Returns a [Vec] containing tuples of (name, id) for all simple sensors available in the given [Devices].
fn get_identifiers_of_simple_sensors(devices: &Devices) -> Vec<(String, u16)> {
    let mut master_names_and_ids: Vec<(String, u16)> = Vec::new();
    devices
        .simple_sensors
        .iter()
        .for_each(|sensor| master_names_and_ids.push((sensor.name.clone(), sensor.id)));
    master_names_and_ids
}

/// Returns a [Vec] containing tuples of (name, id) for all TDS sensors available in the given [Devices].
fn get_identifiers_of_tds_sensors(devices: &Devices) -> Vec<(String, u16)> {
    let mut master_names_and_ids: Vec<(String, u16)> = Vec::new();
    devices
        .tds_sensors
        .iter()
        .for_each(|sensor| master_names_and_ids.push((sensor.name.clone(), sensor.id)));
    master_names_and_ids
}

/// Render input fields specific to [ActionType::SimplePumpAmountAction].
#[component]
fn SimplePumpAmountActionInput(
    amount_milliliters: Signal<Option<Milliliter>>,
    esp_id: String,
) -> Element {
    let amount_input_params = ValidatedNumberInputParameters::new(
        t!("EditRoutine_AmountToPumpMilliliters").to_string(),
        amount_milliliters,
    )
    .data_testid("input-simple-pump-amount-action-amount")
    .clone();

    let aquarium_hint_params = AquariumHintParameters::new(&esp_id).with_volume().clone();

    rsx! {
        AquariumHints { parameters: aquarium_hint_params }
        ValidatedNumberInput { parameters: amount_input_params }
    }
}

/// Render input fields specific to [ActionType::DS18B20NotifyTemperatureAction].
/// * `esp_id` The id of the ESP DS18B20 master belongs to.
/// * `action_target_id` The id of the [DS18B20Master] which shall be used.
/// * `selected_node` [Signal] which contains the initial DS18B20 node name. It is also used to retrieve the newly selected one.
#[component]
fn DS18B20NotifyTemperatureActionInput(
    esp_id: String,
    action_target_id: Option<u16>,
    ds18b20_node: Signal<Option<String>>,
    notification_target_ids: Signal<Vec<u8>>,
) -> Element {
    rsx! {
        DS18B20NodeSelect {
            esp_id: esp_id.clone(),
            device_id: action_target_id,
            selected_node: ds18b20_node,
        }
        label { class: "input-label", {t!("EditAction_NotificationTargets")} }
        NotificationTargetsCheckboxSelect { esp_id, selected_targets: notification_target_ids }
    }
}

/// Renders a select which allows selecting a node of a [DS18B20Master].
/// * `esp_id` The id of the ESP the node belongs to.
/// * `device_id` The id of the [DS18B20Master] whose nodes shall be selectable.
/// * `selected_node` [Signal] which contains the initial node name. It is also used to retrieve the newly selected one.
#[component]
pub fn DS18B20NodeSelect(
    esp_id: String,
    device_id: Option<u16>,
    selected_node: Signal<Option<String>>,
) -> Element {
    let initially_selected_node = selected_node().unwrap_or_default();
    let ds18b20_master_id = device_id.unwrap_or(NO_TARGET_DEVICE_SELECTED);

    let device_configs_signal = get_device_configs_from_context();
    let device_config = get_device_config_or_default(&esp_id, &device_configs_signal);
    let nodes: Vec<String> = get_ds18b20_master(&ds18b20_master_id.to_string(), &device_config)
        .iter()
        .flat_map(|master| master.nodes.clone())
        .map(|node| node.name)
        .collect();

    // Unset node if the selected node no longer exists
    let nodes_clone = nodes.clone();
    let mut check_availability_of_selected_node = use_effect(move || {
        let current_node = selected_node.peek().clone();
        dioxus::logger::tracing::info!("Available nodes: {:?}", nodes_clone);
        if let Some(node_name) = current_node
            && !nodes_clone.contains(&node_name)
        {
            selected_node.set(None);
        }
    });
    // Check validity of selected node on every render since selected DS18B20 master can change
    check_availability_of_selected_node.mark_dirty();

    rsx! {
        label { class: "input-label", {t!("EditRoutine_DS18B20Node")} }
        select {
            onchange: move |event| {
                let selected_node_name = event.value();
                if selected_node_name.is_empty() {
                    selected_node.set(None);
                } else {
                    selected_node.set(Some(selected_node_name));
                }
            },
            "data-testid": "select-ds18b20-node",
            option { value: "", "data-testid": "option-ds18b20-node-none-selected",
                {t!("EditRoutine_SelectDS18B20Node")}
            }
            {
                nodes
                    .iter()
                    .map(|node_name| {
                        rsx! {
                            option {
                                value: "{node_name}",
                                initial_selected: "{initially_selected_node == *node_name}",
                                "data-testid": "option-ds18b20-node-".to_owned() + node_name,
                                "{node_name}"
                            }
                        }
                    })
            }
        }
    }
}

/// Render input fields specific to [ActionType::NotifyAction].
/// * `message` [Signal] which contains the initial message. It is also used to retrieve the newly selected one.
/// * `severity_level` [Signal] which contains the initial severity level. It is also used to retrieve the newly selected one.
/// * `source` [Signal] which contains the initial source. It is also used to retrieve the newly selected one.
/// * `notification_target_ids` [Signal] which contains the initial notification target ids. It is also used to retrieve the newly selected ones.
#[component]
fn NotifyActionInput(
    esp_id: String,
    message: Signal<Option<String>>,
    severity_level: Signal<SeverityLevel>,
    source: Signal<Option<String>>,
    notification_target_ids: Signal<Vec<u8>>,
) -> Element {
    let message_input_params =
        ValidatedTextInputParameters::new(t!("EditRoutine_NotifyMessage").to_string(), message)
            .data_testid("input-notify-action-message")
            .clone();
    let source_input_params =
        ValidatedTextInputParameters::new(t!("EditRoutine_NotifySource").to_string(), source)
            .data_testid("input-notify-action-source")
            .clone();
    rsx! {
        ValidatedTextInput { parameters: message_input_params }
        SeverityLevelSelect { selected_severity_level: severity_level }
        ValidatedTextInput { parameters: source_input_params }
        label { class: "input-label", {t!("EditAction_NotificationTargets")} }
        NotificationTargetsCheckboxSelect { esp_id, selected_targets: notification_target_ids }
    }
}

/// Render input fields specific to [ActionType::TDSSensorNotifyValueAction].
/// * `notification_target_ids` [Signal] which contains the initial notification target ids. It is also used to retrieve the newly selected ones.
#[component]
fn TDSSensorNotifyValueActionInput(
    esp_id: String,
    notification_target_ids: Signal<Vec<u8>>,
) -> Element {
    rsx! {
        NotificationTargetsCheckboxSelect { esp_id, selected_targets: notification_target_ids }
    }
}

/// Renders a select which allows selecting the [SeverityLevel] for a [NotifyAction].
/// * `selected_severity_level` [Signal] which contains the initial severity level. It is also used to retrieve the newly selected one.
#[component]
fn SeverityLevelSelect(selected_severity_level: Signal<SeverityLevel>) -> Element {
    let initially_selected_level: SeverityLevelWrapper =
        selected_severity_level().try_into().unwrap_or_default();

    rsx! {
        label { class: "input-label", {t!("EditRoutine_NotifySeverityLevel")} }
        select {
            onchange: move |event| {
                let selected_level = event.parsed::<SeverityLevelWrapper>().unwrap_or_default();
                selected_severity_level.set(SeverityLevel::from(selected_level));
            },
            "data-testid": "select-severity-level",
            {
                SeverityLevelWrapper::iter()
                    .map(|level| {
                        let level_identifier = level.to_string();
                        let level_label = level.get_label();
                        rsx! {
                            option {
                                key: "{level_identifier}",
                                value: "{level_identifier}",
                                initial_selected: "{initially_selected_level.to_string() == *level_identifier}",
                                "data-testid": "option-severity-level-".to_owned() + &level_identifier,
                                "{level_label}"
                            }
                        }
                    })
            }
        }
    }
}

/// Render input fields specific to [ActionType::DS18B20NotifyTemperatureAction].
/// * `event_signal` [Signal] containing the initial event when the component is rendered. The edited event can be retrieved later.
/// * `esp_id` The id of ESP on which the event will be triggered.
/// * `errors_signal` [Signal] which will be populated with validation errors of the input.
#[component]
fn SimplePumpUntilEventActionInput(
    event_signal: Signal<Option<Event>>,
    esp_id: String,
    errors_signal: Signal<Vec<String>>,
) -> Element {
    rsx! {
        label { class: "input-label", {t!("EditAction_Event")} }
        EventInput {
            event_to_edit: event_signal().unwrap_or_default(),
            valid_event_signal: event_signal,
            esp_id,
            errors_signal,
        }
    }
}

/// Wrapper for [ActionType] which supports iterating over variants and creating the type from a string.
#[derive(Debug, EnumIter, EnumString, Default, Display, PartialEq)]
pub enum ActionTypeWrapper {
    #[default]
    SimplePumpAmountAction,
    DS18B20NotifyTemperatureAction,
    NotifyAction,
    SimplePumpUntilEventAction,
    TDSSensorNotifyValueAction,
    AQLightSetDutyAction,
    AQLightSetModeAction,
    AQLightNotifyInputRegistersAction,
}

impl ActionTypeWrapper {
    pub fn get_label(&self) -> String {
        match self {
            ActionTypeWrapper::SimplePumpAmountAction => {
                t!("EditAction_SimplePumpAmountAction").to_string()
            }
            ActionTypeWrapper::DS18B20NotifyTemperatureAction => {
                t!("EditAction_Ds18b20NotifyTemperatureAction").to_string()
            }
            ActionTypeWrapper::NotifyAction => t!("EditAction_NotifyAction").to_string(),
            ActionTypeWrapper::SimplePumpUntilEventAction => {
                t!("EditAction_SimplePumpUntilEventAction").to_string()
            }
            ActionTypeWrapper::TDSSensorNotifyValueAction => {
                t!("EditAction_TdsSensorNotifyValueAction").to_string()
            }
            ActionTypeWrapper::AQLightSetDutyAction => {
                t!("EditAction_AQLightSetDutyAction").to_string()
            }
            ActionTypeWrapper::AQLightSetModeAction => {
                t!("EditAction_AQLightSetModeAction").to_string()
            }
            ActionTypeWrapper::AQLightNotifyInputRegistersAction => {
                t!("EditAction_AQLightNotifyInputRegistersAction").to_string()
            }
        }
    }
}

impl From<ActionTypeWrapper> for ActionType {
    fn from(value: ActionTypeWrapper) -> Self {
        match value {
            ActionTypeWrapper::SimplePumpAmountAction => ActionType::SimplePumpAmountAction,
            ActionTypeWrapper::DS18B20NotifyTemperatureAction => {
                ActionType::DS18B20NotifyTemperatureAction
            }
            ActionTypeWrapper::NotifyAction => ActionType::NotifyAction,
            ActionTypeWrapper::SimplePumpUntilEventAction => ActionType::SimplePumpUntilEventAction,
            ActionTypeWrapper::TDSSensorNotifyValueAction => ActionType::TDSSensorNotifyValueAction,
            ActionTypeWrapper::AQLightSetDutyAction => ActionType::AQLightSetDutyAction,
            ActionTypeWrapper::AQLightSetModeAction => ActionType::AQLightSetModeAction,
            ActionTypeWrapper::AQLightNotifyInputRegistersAction => {
                ActionType::AQLightNotifyInputRegistersAction
            }
        }
    }
}

impl TryFrom<ActionType> for ActionTypeWrapper {
    type Error = InternalError;

    fn try_from(value: ActionType) -> Result<Self, Self::Error> {
        match value {
            ActionType::SimplePumpAmountAction => Ok(ActionTypeWrapper::SimplePumpAmountAction),
            ActionType::DS18B20NotifyTemperatureAction => {
                Ok(ActionTypeWrapper::DS18B20NotifyTemperatureAction)
            }
            ActionType::DS18B20SearchNodesAction => Err(InternalError::ConversionError {
                what: "ActionType to ActionTypeWrapper".to_string(),
                why: "ActionType::DS18B20SearchNodesAction is not supported for use in routines"
                    .to_string(),
            }),
            ActionType::NotifyAction => Ok(ActionTypeWrapper::NotifyAction),
            ActionType::SimplePumpUntilEventAction => {
                Ok(ActionTypeWrapper::SimplePumpUntilEventAction)
            }
            ActionType::TDSSensorNotifyValueAction => {
                Ok(ActionTypeWrapper::TDSSensorNotifyValueAction)
            }
            ActionType::TDSSensorCalibrationAction => Err(InternalError::ConversionError {
                what: "ActionType to ActionTypeWrapper".to_string(),
                why: "ActionType::TDSSensorCalibrationAction is not supported for use in routines"
                    .to_string(),
            }),
            ActionType::AQLightSetNodeAddressAction => Err(InternalError::ConversionError {
                what: "ActionType to ActionTypeWrapper".to_string(),
                why: "ActionType::AQLightSetNodeAddressAction is not supported for use in routines"
                    .to_string(),
            }),
            ActionType::AQLightSetModeAction => Ok(ActionTypeWrapper::AQLightSetModeAction),
            ActionType::AQLightSetDutyAction => Ok(ActionTypeWrapper::AQLightSetDutyAction),
            ActionType::AQLightNotifyInputRegistersAction => {
                Ok(ActionTypeWrapper::AQLightNotifyInputRegistersAction)
            }
        }
    }
}

/// Wrapper for [SeverityLevel] which supports iterating over variants and creating the type from a string.
/// Only the variants which shall be usable in the routine builder are available.
#[derive(Debug, EnumIter, EnumString, Default, Display, PartialEq)]
enum SeverityLevelWrapper {
    #[default]
    Info,
    Warning,
}

impl SeverityLevelWrapper {
    pub fn get_label(&self) -> String {
        match self {
            SeverityLevelWrapper::Info => t!("EditAction_SeverityLevelInfo").to_string(),
            SeverityLevelWrapper::Warning => t!("EditAction_SeverityLevelWarning").to_string(),
        }
    }
}

impl From<SeverityLevelWrapper> for SeverityLevel {
    fn from(value: SeverityLevelWrapper) -> Self {
        match value {
            SeverityLevelWrapper::Warning => SeverityLevel::Warning,
            SeverityLevelWrapper::Info => SeverityLevel::Info,
        }
    }
}

impl TryFrom<SeverityLevel> for SeverityLevelWrapper {
    type Error = InternalError;

    fn try_from(value: SeverityLevel) -> Result<Self, Self::Error> {
        let error_what = "SeverityLevel to SeverityLevelWrapper".to_string();
        match value {
            SeverityLevel::Error => Err(InternalError::ConversionError {
                what: error_what,
                why: "SeverityLevel::Error is not supported for use in routines".to_string(),
            }),
            SeverityLevel::Warning => Ok(SeverityLevelWrapper::Warning),
            SeverityLevel::Info => Ok(SeverityLevelWrapper::Info),
            SeverityLevel::Debug => Err(InternalError::ConversionError {
                what: error_what,
                why: "SeverityLevel::Debug is not supported for use in routines".to_string(),
            }),
            SeverityLevel::Trace => Err(InternalError::ConversionError {
                what: error_what,
                why: "SeverityLevel::Trace is not supported for use in routines".to_string(),
            }),
        }
    }
}
