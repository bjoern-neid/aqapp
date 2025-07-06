use crate::backend::error_handling::InternalError;
use crate::backend::persistency::device_config::{
    get_device_config, get_device_configs_from_context, get_ds18b20_master,
};
use crate::backend::persistency::error_handling::PersistencyError;
use crate::backend::persistency::esp::get_esp;
use crate::backend::persistency::initialization::is_storage_loaded;
use crate::backend::persistency::routine::{
    get_routine, get_routines, get_routines_from_context, save_routines, validate_action,
    RoutineBuilder,
};
use crate::components::error_handling::{render_error_view, render_errors, render_load_screen};
use crate::components::input_validation::{
    ValidatedNumberInput, ValidatedNumberInputParameters, ValidatedTextInput,
    ValidatedTextInputParameters,
};
use crate::components::ADD_DEVICE_PATH;
use crate::Route;
use aqlib::schemas::action::action_type::ActionType;
use aqlib::schemas::action::simple_pump_amount_action::SimplePumpAmountAction;
use aqlib::schemas::action::Action;
use aqlib::schemas::devices::Devices;
use aqlib::schemas::notification::severity_level::SeverityLevel;
use aqlib::schemas::routine::Routine;
use aqlib::units::Milliliter;
use dioxus::prelude::*;
use rust_i18n::t;
use std::collections::HashMap;
use strum::IntoEnumIterator;
use strum_macros::{Display, EnumIter, EnumString};

const ADD_ACTION_INDEX: usize = usize::MAX;
const NO_ACTION_TARGET_SELECTED_ID: u16 = u16::MAX;

/// Parameters describing the [Action] that is currently being edited.
/// Must be stored in a [Signal] via [`use_context_provider`] so it is available to child components.
#[derive(Clone)]
struct EditActionParameters {
    /// The [Action] to be edited
    currently_edited_action: Action,
    /// The index of the currently edited action in the outer Vec of [`Routine::actions`]
    sequential_index: usize,
    /// The index of the currently edited action in the inner Vec of [`Routine::actions`]
    parallel_index: usize,
    /// If set to true the [EditActionInput] will be shown with the [`Self::currently_edited_action`] as input
    show_edit_action: bool,
}

impl Default for EditActionParameters {
    fn default() -> Self {
        Self {
            currently_edited_action: create_empty_action(),
            sequential_index: ADD_ACTION_INDEX,
            parallel_index: ADD_ACTION_INDEX,
            show_edit_action: false,
        }
    }
}

/// Renders a view allowing to edit the given [Routine].
/// * `esp_id` The id of the [Esp] to which the [Routine] belongs.
/// * `routine_name` The name of the routine to be edited. If a new routine shall be added, [ADD_DEVICE_PATH] shall be passed.
#[component]
pub fn EditRoutineView(esp_id: String, routine_name: String) -> Element {
    if !is_storage_loaded() {
        return render_load_screen();
    }
    if get_esp(&esp_id).is_none() {
        let error_msg = t!("EditDevice_ErrorDeviceNotFound", id = esp_id).to_string();
        return render_error_view(error_msg);
    }

    if routine_name == ADD_DEVICE_PATH {
        return render_view(esp_id, RoutineBuilder::new());
    }
    let routines_signal = get_routines_from_context();
    match get_routine(esp_id.clone(), routine_name.clone(), &routines_signal) {
        Some(routine) => {
            return render_view(esp_id, RoutineBuilder::from(&routine));
        }
        None => {
            let error_msg = t!(
                "EditRoutine_ErrorRoutineNotFound",
                routine_name = routine_name
            )
            .to_string();
            return render_error_view(error_msg);
        }
    }
}

fn render_view(esp_id: String, routine_builder: RoutineBuilder) -> Element {
    let mut custom_errors: Signal<Vec<String>> = use_signal(Vec::new);
    let mut routines_signal = get_routines_from_context();
    let mut routine_builder_signal = use_signal(|| routine_builder.clone());

    let initial_name = use_signal(|| routine_builder.name.clone());
    let mut new_name: Signal<Option<String>> = use_signal(|| routine_builder.name.clone());
    let name_input_params =
        ValidatedTextInputParameters::new(t!("EditRoutine_Name").to_string(), new_name);
    let mut new_actions: Signal<Vec<Vec<Action>>> = use_signal(|| routine_builder.actions.clone());
    let edit_action_params = EditActionParameters::default();
    let mut edit_action_params_signal = use_signal(|| edit_action_params);
    edit_action_params_signal = use_context_provider(|| edit_action_params_signal);

    let mut validate = {
        let esp_id_clone = esp_id.clone();
        move || {
            let mut errors: Vec<String> = Vec::new();
            if edit_action_params_signal().show_edit_action {
                errors.push(t!("EditRoutine_ErrorSaveCurrentlyEditedActionFirst").to_string());
            }

            if new_name().unwrap_or_default() == ADD_DEVICE_PATH {
                errors.push(t!("EditRoutine_ErrorNameNotAllowed").to_string());
            }
            if !validate_unique_routine_name(
                &esp_id_clone,
                &new_name(),
                &initial_name(),
                &routines_signal,
            ) {
                errors.push(t!("EditRoutine_ErrorNameAlreadyExists").to_string());
            }

            let mut builder = routine_builder_signal();
            builder.name(new_name().unwrap_or_default());
            builder.actions(new_actions());

            custom_errors.set(errors.clone());
            if !errors.is_empty() {
                return false;
            }
            routine_builder_signal.set(builder);
            true
        }
    };

    let save = {
        let esp_id_clone = esp_id.clone();
        move |_| {
            if !validate() {
                return;
            }
            let new_routine = routine_builder_signal().build();

            let mut all_routines = get_routines(&esp_id_clone, &routines_signal);
            if let Some(old_name) = initial_name() {
                if let Some(old_index) = get_position_of_routine(&all_routines, &old_name) {
                    all_routines.remove(old_index);
                }
            }

            all_routines.push(new_routine);
            save_routines(&esp_id_clone, &all_routines, &mut routines_signal);
            router().push(Route::RoutinesView {
                esp_id: esp_id_clone.clone(),
            });
        }
    };

    rsx! {
        div { class: "view-container",

            form { class: "view-content form-content", onsubmit: save,
                {render_errors(custom_errors())}

                ValidatedTextInput { parameters: name_input_params }
                label { class: "input-label", {t!("EditRoutine_Actions")} }
                div { class: "routine-container routine-container-sequential",
                    if edit_action_params_signal().show_edit_action {

                        EditActionInput {
                            actions_signal: new_actions,
                            esp_id: esp_id.clone(),
                            errors_signal: custom_errors,
                        }
                    } else {
                        for (sequential_index , parallel_actions_container) in new_actions().into_iter().enumerate() {
                            div { class: "routine-container routine-container-parallel",
                                for (parallel_index , action) in parallel_actions_container.into_iter().enumerate() {
                                    ActionContainer {
                                        action,
                                        sequential_index,
                                        parallel_index,
                                        actions_signal: new_actions,
                                    }
                                }
                                button {
                                    class: "button button-small primary-button",
                                    r#type: "button",
                                    onclick: move |_| {
                                        let edit_action_params = EditActionParameters {
                                            sequential_index,
                                            show_edit_action: true,
                                            ..Default::default()
                                        };
                                        edit_action_params_signal.set(edit_action_params);
                                    },
                                    {t!("EditRoutine_AddParallelAction")}
                                }
                            }
                        }
                        button {
                            class: "button button-small primary-button",
                            r#type: "button",
                            onclick: move |_| {
                                let mut edit_action_params = EditActionParameters {
                                    show_edit_action: true,
                                    ..Default::default()
                                };
                                edit_action_params.show_edit_action = true;
                                edit_action_params_signal.set(edit_action_params);
                            },
                            {t!("EditRoutine_AddSequentialAction")}
                        }
                    }
                }
                button { class: "button primary-button", r#type: "submit", {t!("EditRoutine_Save")} }
            }
        }
    }
}

fn validate_unique_routine_name(
    esp_id: &str,
    new_name: &Option<String>,
    initial_name: &Option<String>,
    routines_signal: &Signal<HashMap<String, Vec<Routine>>>,
) -> bool {
    if new_name == initial_name {
        return true;
    }
    let routines = get_routines(esp_id, routines_signal);
    get_position_of_routine(&routines, &new_name.clone().unwrap_or_default()).is_none()
}

/// Returns the index of the [Routine] with the given name in the given [Vec] or [None] if it does not exist.
fn get_position_of_routine(routines: &Vec<Routine>, routine_name: &str) -> Option<usize> {
    routines
        .iter()
        .position(|routine| routine.name == routine_name)
}

// TODO: Extract component reusable in actions view. Instead of actions_signal pass signal containing the action.
// On submit validate and set the action signal value. Read action signal in effect in EditRoutineView and perform view specific save logic with indices there.
#[component]
fn EditActionInput(
    actions_signal: Signal<Vec<Vec<Action>>>,
    esp_id: String,
    errors_signal: Signal<Vec<String>>,
) -> Element {
    let mut edit_action_parameters_signal = use_context::<Signal<EditActionParameters>>();
    let edit_action_parameters = edit_action_parameters_signal();
    let mut custom_errors: Signal<Vec<String>> = use_signal(|| Vec::new());

    let action = edit_action_parameters.currently_edited_action.clone();
    let new_action_type = use_signal(|| action.action_type);
    let new_action_target = use_signal(|| action.action_target_id);
    let new_simple_pump_amount_action_amount =
        use_signal(|| action.simple_pump_amount_action_amount);
    let new_ds18b20_notify_temperature_action_node_name =
        use_signal(|| action.ds18b20_notify_temperature_action_node_name);
    let new_notification_target_ids = use_signal(|| action.notification_target_ids);
    let new_notify_action_message = use_signal(|| action.notify_action_message);
    let new_notify_action_severity_level =
        use_signal(|| action.notify_action_severity_level.unwrap_or_default());
    let new_notify_action_source = use_signal(|| action.notify_action_source);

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
            // Has only action target id already set above
            ActionType::DS18B20SearchNodesAction => {}
        }
        action
    };

    let mut validate_action = move |action: &Action| {
        let validation_errors = validate_action(action);
        errors_signal.set(validation_errors.clone());
        validation_errors.is_empty()
    };

    // Option 1: Use form tag for nested form but move it outside the outer form.
    // Option 2: Do not use form tag for nested form. Manually validate via parameters.valid_value on click of submit button.
    rsx! {
        div { class: "routine-container routine-container-parallel",
            div { class: "nested-form",
                {render_errors(custom_errors())}
                ActionTypeSelect { action_type_signal: new_action_type }
                if new_action_type() != ActionType::NotifyAction {
                    ActionTargetSelect {
                        esp_id: esp_id.clone(),
                        action_type: new_action_type(),
                        selected_action_target_id: new_action_target,
                        errors_signal,
                    }
                }
                match new_action_type() {
                    ActionType::SimplePumpAmountAction => {
                        rsx! {
                            SimplePumpAmountActionInput { amount_milliliters: new_simple_pump_amount_action_amount }
                        }
                    }
                    ActionType::DS18B20NotifyTemperatureAction => {
                        rsx! {
                            DS18B20NotifyTemperatureActionInput {
                                esp_id: esp_id.clone(),
                                action_target_id: new_action_target(),
                                ds18b20_node: new_ds18b20_notify_temperature_action_node_name,
                            }
                        }
                    }
                    ActionType::DS18B20SearchNodesAction => rsx! {},
                    ActionType::NotifyAction => rsx! {
                        NotifyActionInput {
                            message: new_notify_action_message,
                            severity_level: new_notify_action_severity_level,
                            source: new_notify_action_source,
                            notification_target_ids: new_notification_target_ids,
                        }
                    },
                }
                button {
                    class: "button button-small primary-button",
                    r#type: "button",
                    onclick: move |_| {
                        let mut edit_action_parameters_clone = edit_action_parameters.clone();
                        let action = create_action();
                        if !validate_action(&action) {
                            return Ok(());
                        }
                        let mut actions = actions_signal();
                        if edit_action_parameters_clone.sequential_index == ADD_ACTION_INDEX {
                            let new_parallel_actions_container: Vec<Action> = vec![action];
                            actions.push(new_parallel_actions_container);
                        } else {
                            let parallel_actions_container = actions
                                .get_mut(edit_action_parameters_clone.sequential_index)
                                .ok_or(PersistencyError::GenericPersistencyError)?;
                            if edit_action_parameters_clone.parallel_index == ADD_ACTION_INDEX {
                                parallel_actions_container.push(action);
                            } else {
                                let existing_action = parallel_actions_container
                                    .get_mut(edit_action_parameters_clone.parallel_index)
                                    .ok_or(PersistencyError::GenericPersistencyError)?;
                                *existing_action = action;
                            }
                        }
                        dioxus::logger::tracing::info!("new actions: {:?}", actions.clone());
                        actions_signal.set(actions);
                        edit_action_parameters_clone.show_edit_action = false;
                        edit_action_parameters_signal.set(edit_action_parameters_clone);
                        Ok(())
                    },
                    {t!("EditRoutine_Submit")}
                }
            }
        }
    }
}

fn create_empty_action() -> Action {
    Action {
        action_type: ActionType::default(),
        action_target_id: None,
        simple_pump_amount_action_amount: None,
        ds18b20_notify_temperature_action_node_name: None,
        notification_target_ids: Vec::new(),
        notify_action_message: None,
        notify_action_severity_level: None,
        notify_action_source: None,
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
            {
                ActionTypeWrapper::iter()
                    .map(|type_wrapper| {
                        let type_label = type_wrapper.to_string();
                        rsx! {
                            option {
                                key: "{type_wrapper}",
                                value: "{type_wrapper}",
                                initial_selected: "{initially_selected_type == type_wrapper}",
                                "{type_label}"
                            }
                        }
                    })
            }
        }
    }
}

/// Renders a select which allows selecting a device as action target.
/// * `esp_id` The id of the ESP whose devices shall be considered
/// * `action_type` The [ActionType] for which to list compatible devices
/// * `selected_action_target_id` [Signal] which contains the initial action target id. It is also used to retrieve the newly selected one.
/// * `errors_signal` [Signal] used to show errors in the parent view
#[component]
fn ActionTargetSelect(
    esp_id: String,
    action_type: ActionType,
    selected_action_target_id: Signal<Option<u16>>,
    errors_signal: Signal<Vec<String>>,
) -> Element {
    // TODO: Handle case where initial target id does not exist for esp anymore - default to None selection
    let initially_selected_target_id =
        selected_action_target_id().unwrap_or(NO_ACTION_TARGET_SELECTED_ID);

    let device_configs_signal = get_device_configs_from_context();
    let device_config = get_device_config(&esp_id, &device_configs_signal);
    let allowed_devices = match device_config {
        Some(devices) => get_allowed_device_identifiers(&action_type, &devices),
        None => {
            let mut errors: Vec<String> = Vec::new();
            errors.push(t!("EditRoutine_ErrorDeviceConfigNotRetrievedForEsp").to_string());
            errors_signal.set(errors);
            Vec::new()
        }
    };

    rsx! {
        label { class: "input-label", {t!("EditRoutine_ActionTarget")} }
        select {
            onchange: move |event| {
                let selected_id = event.parsed::<u16>().ok();
                selected_action_target_id.set(selected_id);
            },
            option {
                key: "{NO_ACTION_TARGET_SELECTED_ID}",
                value: "{NO_ACTION_TARGET_SELECTED_ID}",
                {t!("EditRoutine_SelectActionTarget")}
            }
            {
                allowed_devices
                    .iter()
                    .map(|(name, id)| {
                        let device_label = format!("{name} ({id})");
                        rsx! {
                            option {
                                key: "{id}",
                                value: "{id}",
                                initial_selected: "{initially_selected_target_id == *id}",
                                "{device_label}"
                            }
                        }
                    })
            }
        }
    }
}

/// Returns a [Vec] containing tuples of (name, id) for all devices which can be selected as [ActionTarget] for the given [ActionType].
/// Only devices from the given [Devices] are considered.
fn get_allowed_device_identifiers(
    action_type: &ActionType,
    devices: &Devices,
) -> Vec<(String, u16)> {
    match action_type {
        ActionType::SimplePumpAmountAction => get_identifiers_of_simple_pumps(devices),
        ActionType::DS18B20NotifyTemperatureAction => get_identifiers_of_ds18b20_masters(devices),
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

/// Render input fields specific to [ActionType::SimplePumpAmountAction].
#[component]
fn SimplePumpAmountActionInput(amount_milliliters: Signal<Option<Milliliter>>) -> Element {
    let amount_input_params = ValidatedNumberInputParameters::new(
        t!("EditRoutine_AmountToPumpMilliliters").to_string(),
        amount_milliliters,
    );

    rsx! {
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
) -> Element {
    rsx! {
        DS18B20NodeSelect { esp_id, action_target_id, selected_node: ds18b20_node }
    }
}

/// Renders a select which allows selecting a node of a [DS18B20Master].
/// * `esp_id` The id of the ESP the node belongs to.
/// * `action_target_id` The id of the [DS18B20Master] whose nodes shall be selectable.
/// * `selected_node` [Signal] which contains the initial node name. It is also used to retrieve the newly selected one.
#[component]
fn DS18B20NodeSelect(
    esp_id: String,
    action_target_id: Option<u16>,
    selected_node: Signal<Option<String>>,
) -> Element {
    let initially_selected_node = selected_node().unwrap_or_default();
    let ds18b20_master_id = action_target_id.unwrap_or(NO_ACTION_TARGET_SELECTED_ID);

    let device_configs_signal = get_device_configs_from_context();
    let device_config = get_device_config(&esp_id, &device_configs_signal);
    let nodes = match device_config {
        Some(devices) => get_ds18b20_master(&ds18b20_master_id.to_string(), &devices)
            .map(|master| master.nodes.clone())
            .unwrap_or_default(),
        None => Vec::new(),
    };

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
            option { key: "", value: "", {t!("EditRoutine_SelectDS18B20Node")} }
            {
                nodes
                    .iter()
                    .map(|node| {
                        let name = node.name.clone();
                        rsx! {
                            option {
                                key: "{name}",
                                value: "{name}",
                                initial_selected: "{initially_selected_node == *name}",
                                "{name}"
                            }
                        }
                    })
            }
        }
    }
}

/// Render input fields specific to [ActionType::NotifyAction].#
/// * `message` [Signal] which contains the initial message. It is also used to retrieve the newly selected one.
/// * `severity_level` [Signal] which contains the initial severity level. It is also used to retrieve the newly selected one.
/// * `source` [Signal] which contains the initial source. It is also used to retrieve the newly selected one.
/// * `notification_target_ids` [Signal] which contains the initial notification target ids. It is also used to retrieve the newly selected ones.
#[component]
fn NotifyActionInput(
    message: Signal<Option<String>>,
    severity_level: Signal<SeverityLevel>,
    source: Signal<Option<String>>,
    notification_target_ids: Signal<Vec<u8>>,
) -> Element {
    let message_input_params =
        ValidatedTextInputParameters::new(t!("EditRoutine_NotifyMessage").to_string(), message);
    let sourceinput_params =
        ValidatedTextInputParameters::new(t!("EditRoutine_NotifySource").to_string(), source);
    rsx! {
        ValidatedTextInput { parameters: message_input_params }
        SeverityLevelSelect { selected_severity_level: severity_level }
        ValidatedTextInput { parameters: sourceinput_params }
    }
}

/// Renders a select which allows selecting the [SeverityLevel] for a [NotifyAction].
/// * `selected_severity_level` [Signal] which contains the initial severity level. It is also used to retrieve the newly selected one.
#[component]
fn SeverityLevelSelect(selected_severity_level: Signal<SeverityLevel>) -> Element {
    let initially_selected_level: SeverityLevelWrapper =
        selected_severity_level().try_into().unwrap_or_default();

    rsx! {
        label { class: "input-label", {t!("EditRoutine_SeverityLevel")} }
        select {
            onchange: move |event| {
                let selected_level = event.parsed::<SeverityLevelWrapper>().unwrap_or_default();
                selected_severity_level.set(SeverityLevel::from(selected_level));
            },
            {
                SeverityLevelWrapper::iter()
                    .map(|level| {
                        let level_label = level.to_string();
                        rsx! {
                            option {
                                key: "{level_label}",
                                value: "{level_label}",
                                initial_selected: "{initially_selected_level.to_string() == *level_label}",
                                "{level_label}"
                            }
                        }
                    })
            }
        }
    }
}

/// Render a div which shows basic details of the given [Action] and provides buttons to edit or delete the action.
#[component]
fn ActionContainer(
    action: Action,
    sequential_index: usize,
    parallel_index: usize,
    actions_signal: Signal<Vec<Vec<Action>>>,
) -> Element {
    let mut edit_action_params_signal = use_context::<Signal<EditActionParameters>>();
    let action_label = ActionTypeWrapper::try_from(action.action_type.clone())
        .map(|action_type| action_type.to_string())
        .unwrap_or(t!("EditRoutine_UnsupportedActionType").to_string());

    let edit_action = {
        let action_clone = action.clone();
        move |_| {
            let mut edit_action_params = edit_action_params_signal();
            edit_action_params.currently_edited_action = action_clone.clone();
            edit_action_params.sequential_index = sequential_index;
            edit_action_params.parallel_index = parallel_index;
            edit_action_params.show_edit_action = true;
            edit_action_params_signal.set(edit_action_params);
        }
    };

    let delete_action = move |_| {
        let mut actions = actions_signal();
        let parallel_container = actions
            .get_mut(sequential_index)
            .ok_or(PersistencyError::GenericPersistencyError)?;
        parallel_container.remove(parallel_index);
        // Remove parallel container if last action in it was removed
        if parallel_container.is_empty() {
            actions.remove(sequential_index);
        }
        actions_signal.set(actions);
        Ok(())
    };

    rsx! {
        div { class: "action-container",
            div { {action_label} }
            button {
                class: "button button-small primary-button",
                r#type: "button",
                onclick: edit_action,
                {t!("EditRoutine_Edit")}
            }
            button {
                class: "button button-small button-red",
                r#type: "button",
                onclick: delete_action,
                {t!("EditRoutine_Delete")}
            }
        }
    }
}

/*
#[component]
fn ActionDiv(action: Action) -> Element {
    match action.action_type {
        aqlib::schemas::action::action_type::ActionType::SimplePumpAmountAction => todo!(),
        aqlib::schemas::action::action_type::ActionType::DS18B20NotifyTemperatureAction => todo!(),
        aqlib::schemas::action::action_type::ActionType::DS18B20SearchNodesAction => todo!(),
        aqlib::schemas::action::action_type::ActionType::NotifyAction => todo!(),
    }
}*/

/// Wrapper for [ActionType] which supports iterating over variants and creating the type from a string.
#[derive(Debug, EnumIter, EnumString, Default, Display, PartialEq)]
enum ActionTypeWrapper {
    #[default]
    SimplePumpAmountAction,
    DS18B20NotifyTemperatureAction,
    NotifyAction,
}

impl From<ActionTypeWrapper> for ActionType {
    fn from(value: ActionTypeWrapper) -> Self {
        match value {
            ActionTypeWrapper::SimplePumpAmountAction => ActionType::SimplePumpAmountAction,
            ActionTypeWrapper::DS18B20NotifyTemperatureAction => {
                ActionType::DS18B20NotifyTemperatureAction
            }
            ActionTypeWrapper::NotifyAction => ActionType::NotifyAction,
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
