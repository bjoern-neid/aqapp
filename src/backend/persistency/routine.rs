//! This module contains structs and functions used to persist locally edited [Routine]s on the user's device.

use aqlib::schemas::action::Action;
use aqlib::schemas::action::action_type::ActionType;
use aqlib::schemas::event::Event;
use aqlib::schemas::routine::Routine;
use dioxus::prelude::{Signal, Writable, use_context, use_context_provider};
use dioxus::signals::Readable;
use dioxus_sdk::storage::{LocalStorage, use_synced_storage};
use rust_i18n::t;
use std::collections::HashMap;

/// Initializes a persistent signal containing a map from [`Esp::id`] to the locally edited [Routine]s.
/// To ensure the signal is available anywhere in the app using [use_context_provider], the function must be called in the root Dioxus component.
/// It is not sufficient to retrieve the persistent signal via use_persistent anywhere it is needed.
/// The same signal must be used throughout the app to avoid race conditions e.g. due to a write to the signal followed immediately by a redirect.
pub fn init_routines_context() {
    let empty_routines: HashMap<String, Vec<Routine>> = HashMap::new();
    let routines = use_synced_storage::<LocalStorage, HashMap<String, Vec<Routine>>>(
        "edited_routines".to_string(),
        || empty_routines,
    );
    use_context_provider(|| routines);
}

/// Returns the [Signal] containing all stored [Routine]s from the context.
pub fn get_routines_from_context() -> Signal<HashMap<String, Vec<Routine>>> {
    use_context::<Signal<HashMap<String, Vec<Routine>>>>()
}

/// Returns the persisted [Routine]s for the given ESP id. An empty [Vec] is returned if no routines have been persisted for this ESP yet.
pub fn get_routines(esp_id: &str, signal: &Signal<HashMap<String, Vec<Routine>>>) -> Vec<Routine> {
    let mut routines = signal().get(esp_id).cloned().unwrap_or(Vec::new());
    sort_routines_by_name(&mut routines);
    routines
}

/// Returns the persisted [Routine]s for the given ESP id. An empty [Vec] is returned if no routines have been persisted for this ESP yet.
/// In contrast to [`get_routines`] calling this method does not subscribe to the provided signal.
pub fn get_routines_without_subscribing(
    esp_id: &str,
    signal: &Signal<HashMap<String, Vec<Routine>>>,
) -> Vec<Routine> {
    let mut routines = signal
        .peek()
        .clone()
        .get(esp_id)
        .cloned()
        .unwrap_or(Vec::new());
    sort_routines_by_name(&mut routines);
    routines
}

/// Sorts the routines by their names to avoid showing diffs for re-ordered but unchanged elements.
pub fn sort_routines_by_name(routines: &mut Vec<Routine>) {
    routines.sort_by_key(|routine| routine.name.clone());
}

/// Persist the given routines config for the given ESP.
pub fn save_routines(
    esp_id: &str,
    routines: &Vec<Routine>,
    signal: &mut Signal<HashMap<String, Vec<Routine>>>,
) {
    let mut all_routines = signal();
    all_routines.insert(esp_id.to_string(), routines.clone());
    dioxus::logger::tracing::info!("{}", serde_json::to_string_pretty(&all_routines).unwrap());
    signal.set(all_routines);
}

/// Delete the locally saved [Routine]s of the [Esp] with the given id if it exists.
pub fn delete_routines(esp_id: &str, signal: &mut Signal<HashMap<String, Vec<Routine>>>) {
    let mut all_routines = signal();
    all_routines.remove(esp_id);
    signal.set(all_routines);
}

/// Returns the [Routine] on the given [Esp] with the given name or [None] if no such routine exists.
pub fn get_routine(
    esp_id: String,
    routine_name: String,
    signal: &Signal<HashMap<String, Vec<Routine>>>,
) -> Option<Routine> {
    signal().get(&esp_id).and_then(|routines| {
        routines
            .iter()
            .find(|routine| routine.name == routine_name)
            .cloned()
    })
}

/// A builder used to convert a [Routine] to a format to display its attributes in a view and vice versa.
#[derive(Clone)]
pub struct RoutineBuilder {
    pub name: Option<String>,
    pub event: Option<Event>,
    pub actions: Vec<Vec<Action>>,
}

impl RoutineBuilder {
    pub fn new() -> Self {
        Self {
            name: None,
            event: None,
            actions: Vec::new(),
        }
    }

    pub fn from(routine: &Routine) -> Self {
        Self {
            name: Some(routine.name.clone()),
            event: Some(routine.event.clone()),
            actions: routine.actions.clone(),
        }
    }

    pub fn name(&mut self, name: String) -> &mut Self {
        self.name = Some(name);
        self
    }

    pub fn event(&mut self, event: Event) -> &mut Self {
        self.event = Some(event);
        self
    }

    pub fn actions(&mut self, actions: Vec<Vec<Action>>) -> &mut Self {
        self.actions = actions;
        self
    }

    pub fn build(&mut self) -> Routine {
        Routine {
            name: self.name.clone().unwrap_or_default(),
            event: self.event.clone().unwrap_or_default(),
            actions: self.actions.clone(),
            error_notification_target_ids: Vec::new(),
        }
    }
}

/// Checks if the given [Action] has valid values for all fields required by the [`Action::action_type`].
/// Returns a [Vec] containing all validation errors. If the action is valid, an empty [Vec] is returned.
pub fn validate_action(action: &Action) -> Vec<String> {
    let mut errors: Vec<String> = Vec::new();
    if action.action_type != ActionType::NotifyAction && action.action_target_id.is_none() {
        errors.push(
            t!(
                "Validation_ErrorOptionMustBeSome",
                label = t!("EditRoutine_TargetDevice")
            )
            .to_string(),
        );
    }
    if [
        ActionType::AQLightSetModeAction,
        ActionType::AQLightSetDutyAction,
        ActionType::AQLightNotifyInputRegistersAction,
    ]
    .contains(&action.action_type)
    {
        if action.aqlight_action_node_address.is_none() {
            errors.push(
                t!(
                    "Validation_ErrorOptionMustBeSome",
                    label = t!("AQLightAction_AQLightNode")
                )
                .to_string(),
            );
        }
    }
    match action.action_type {
        ActionType::SimplePumpAmountAction => {
            if action.simple_pump_amount_action_amount.is_none() {
                errors.push(
                    t!(
                        "Validation_ErrorOptionMustBeSome",
                        label = t!("EditRoutine_AmountToPumpMilliliters")
                    )
                    .to_string(),
                );
            }
        }
        ActionType::DS18B20NotifyTemperatureAction => {
            if action.ds18b20_notify_temperature_action_node_name.is_none() {
                errors.push(
                    t!(
                        "Validation_ErrorOptionMustBeSome",
                        label = t!("EditRoutine_DS18B20Node")
                    )
                    .to_string(),
                );
            }
        }
        ActionType::NotifyAction => {
            if action.notify_action_message.is_none() {
                errors.push(
                    t!(
                        "Validation_ErrorOptionMustBeSome",
                        label = t!("EditRoutine_NotifyMessage")
                    )
                    .to_string(),
                );
            }
            if action.notify_action_severity_level.is_none() {
                errors.push(
                    t!(
                        "Validation_ErrorOptionMustBeSome",
                        label = t!("EditRoutine_NotifySeverityLevel")
                    )
                    .to_string(),
                );
            }
            if action.notify_action_source.is_none() {
                errors.push(
                    t!(
                        "Validation_ErrorOptionMustBeSome",
                        label = t!("EditRoutine_NotifySource")
                    )
                    .to_string(),
                );
            }
        }
        // Only available in nodes view
        ActionType::DS18B20SearchNodesAction => {}
        ActionType::SimplePumpUntilEventAction => {
            if action.simple_pump_until_event_action_event.is_none() {
                errors.push(
                    t!(
                        "Validation_ErrorOptionMustBeSome",
                        label = t!("EditAction_Event")
                    )
                    .to_string(),
                );
            }
        }
        // Action target already validated above
        ActionType::TDSSensorNotifyValueAction => {}
        // Only available in calibration view
        ActionType::TDSSensorCalibrationAction => {}
        // Only available in change node address view
        ActionType::AQLightSetNodeAddressAction => {}
        ActionType::AQLightSetModeAction => {
            if action.aqlight_set_mode_action_mode.is_none() {
                errors.push(
                    t!(
                        "Validation_ErrorOptionMustBeSome",
                        label = t!("AQLightAction_Mode")
                    )
                    .to_string(),
                );
            }
            if action.aqlight_action_led_group.is_none() {
                errors.push(
                    t!(
                        "Validation_ErrorOptionMustBeSome",
                        label = t!("AQLightAction_LedGroup")
                    )
                    .to_string(),
                );
            }
        }
        ActionType::AQLightSetDutyAction => {
            if action.aqlight_action_led_group.is_none() {
                errors.push(
                    t!(
                        "Validation_ErrorOptionMustBeSome",
                        label = t!("AQLightAction_LedGroup")
                    )
                    .to_string(),
                );
            }
        }
        // Node address already validated above
        ActionType::AQLightNotifyInputRegistersAction => {}
    }
    errors
}
