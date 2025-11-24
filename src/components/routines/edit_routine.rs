//! This module contains the edit routine view as well as components and functions only used inside this view.

use crate::Route;
use crate::backend::persistency::error_handling::PersistencyError;
use crate::backend::persistency::esp::{get_esp, get_esps_from_context};
use crate::backend::persistency::initialization::is_storage_loaded;
use crate::backend::persistency::routine::{
    RoutineBuilder, get_routine, get_routines, get_routines_from_context, save_routines,
};
use crate::components::commons::{ConfirmDialog, ConfirmDialogParams, JsonEditor};
use crate::components::error_handling::{render_error_view, render_errors, render_load_screen};
use crate::components::input_validation::{ValidatedTextInput, ValidatedTextInputParameters};
use crate::components::{ADD_DEVICE_PATH, ActionTypeWrapper, EditActionInput, EventInput};
use aqlib::schemas::action::Action;
use aqlib::schemas::event::Event;
use aqlib::schemas::routine::Routine;
use dioxus::prelude::*;
use rust_i18n::t;
use std::collections::HashMap;

const ADD_ACTION_INDEX: usize = usize::MAX;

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
            currently_edited_action: Action::default(),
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
    let esps_signal = get_esps_from_context();
    if !is_storage_loaded() {
        return render_load_screen();
    }
    if get_esp(&esp_id, esps_signal).is_none() {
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
    let mut show_json_editor = use_signal(|| false);
    let routine_from_json_editor: Signal<Option<Routine>> = use_signal(|| None);

    let initial_name = use_signal(|| routine_builder.name.clone());
    let mut new_name: Signal<Option<String>> = use_signal(|| routine_builder.name.clone());
    let name_input_params =
        ValidatedTextInputParameters::new(t!("EditRoutine_Name").to_string(), new_name)
            .data_testid("input-routine-name")
            .clone();
    let mut new_event: Signal<Option<Event>> = use_signal(|| routine_builder.event);
    let event_errors: Signal<Vec<String>> = use_signal(Vec::new);
    let mut new_actions: Signal<Vec<Vec<Action>>> = use_signal(|| routine_builder.actions.clone());
    let edit_action_params = EditActionParameters::default();
    let mut edit_action_params_signal = use_signal(|| edit_action_params);
    edit_action_params_signal = use_context_provider(|| edit_action_params_signal);
    let valid_edited_action: Signal<Option<Action>> = use_signal(|| None);
    let action_validation_errors: Signal<Vec<String>> = use_signal(Vec::new);

    let mut dragged_sequential_container_index: Signal<Option<usize>> = use_signal(|| None);

    let mut submit_edited_action = move |action: Action| {
        // Do not subscribe to signal to avoid infinite loop due to use of this closure in effect
        let mut actions = new_actions.peek().clone();
        let edit_action_params = edit_action_params_signal.peek().clone();

        if edit_action_params.sequential_index == ADD_ACTION_INDEX {
            let new_parallel_actions_container: Vec<Action> = vec![action];
            actions.push(new_parallel_actions_container);
        } else {
            let parallel_actions_container = actions
                .get_mut(edit_action_params.sequential_index)
                .ok_or(PersistencyError::GenericPersistencyError)?;
            if edit_action_params.parallel_index == ADD_ACTION_INDEX {
                parallel_actions_container.push(action);
            } else {
                let existing_action = parallel_actions_container
                    .get_mut(edit_action_params.parallel_index)
                    .ok_or(PersistencyError::GenericPersistencyError)?;
                *existing_action = action;
            }
        }
        dioxus::logger::tracing::info!("new actions: {:?}", actions.clone());
        new_actions.set(actions);
        edit_action_params_signal.set(EditActionParameters::default());
        Ok::<(), PersistencyError>(())
    };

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
            errors.extend(event_errors());

            let mut builder = routine_builder_signal();
            builder.name(new_name().unwrap_or_default());
            builder.event(new_event().unwrap_or_default());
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
        let mut validate_clone = validate.clone();

        move |_| {
            if !validate_clone() {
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

    // Update view if JSON editor content is submitted
    use_effect(move || {
        if let Some(routine) = routine_from_json_editor() {
            let builder = RoutineBuilder::from(&routine);
            new_name.set(builder.name.clone());
            new_event.set(builder.event.clone());
            new_actions.set(builder.actions.clone());
            routine_builder_signal.set(builder);
            custom_errors.set(Vec::new());
            show_json_editor.set(false);
        }
    });

    rsx! {
        div { class: "view-container",
            form { class: "view-content form-content", onsubmit: save,
                label { class: "view-heading-label", {t!("EditRoutine_RoutineConfiguration")} }
                {render_errors(custom_errors())}
                if show_json_editor() {
                    JsonEditor {
                        initial_value: routine_builder_signal().build(),
                        valid_value: routine_from_json_editor,
                        show_editor: show_json_editor,
                    }
                } else {
                    button {
                        class: "button button-small primary-button",
                        r#type: "button",
                        onclick: move |_| {
                            if validate() {
                                show_json_editor.set(true);
                            }
                        },
                        "data-testid": "button-edit-routine-edit-routine-in-json-editor",
                        {t!("EditRoutine_SwitchToJsonEditor")}
                    }

                    ValidatedTextInput { parameters: name_input_params }
                    label { class: "input-label", {t!("EditRoutine_Event")} }
                    EventInput {
                        event_to_edit: new_event().unwrap_or_default(),
                        valid_event_signal: new_event,
                        esp_id: esp_id.clone(),
                        errors_signal: event_errors,
                    }
                    label { class: "input-label", {t!("EditRoutine_Actions")} }
                    div { class: "bordered-container bordered-container-primary",
                        if edit_action_params_signal().show_edit_action {

                            EditActionInput {
                                action_to_edit: edit_action_params_signal().currently_edited_action,
                                valid_action_signal: valid_edited_action,
                                esp_id: esp_id.clone(),
                                errors_signal: action_validation_errors,
                                is_parallel_action: edit_action_params_signal().sequential_index != ADD_ACTION_INDEX,
                            }
                            div { class: "horizontal-container",
                                button {
                                    class: "button button-small primary-button",
                                    r#type: "button",
                                    onclick: move |_| {
                                        match valid_edited_action() {
                                            Some(action) => {
                                                let _ = submit_edited_action(action);
                                                custom_errors.set(Vec::new());
                                            }
                                            None => custom_errors.set(action_validation_errors()),
                                        }
                                    },
                                    "data-testid": "button-routine-submit-action",
                                    {t!("EditRoutine_Submit")}
                                }
                                button {
                                    class: "button button-small button-red",
                                    r#type: "button",
                                    onclick: move |_| {
                                        custom_errors.set(Vec::new());
                                        edit_action_params_signal.set(EditActionParameters::default());
                                    },
                                    "data-testid": "button-routine-discard-action",
                                    {t!("EditRoutine_DiscardChanges")}
                                }
                            }
                        } else {
                            for (sequential_index , parallel_actions_container) in new_actions().into_iter().enumerate() {
                                div {
                                    class: "bordered-container action-container-parallel",
                                    draggable: true,
                                    ondragstart: move |_| { dragged_sequential_container_index.set(Some(sequential_index)) },
                                    ondrop: move |_| {
                                        let mut actions = new_actions();
                                        let target_index = sequential_index;
                                        let source_index = dragged_sequential_container_index();
                                        if source_index.is_none() {
                                            return;
                                        }
                                        let dropped_container = actions.get(source_index.unwrap()).cloned();
                                        if dropped_container.is_none() {
                                            return;
                                        }
                                        actions.remove(source_index.unwrap());
                                        if target_index <= source_index.unwrap() {
                                            actions.insert(target_index, dropped_container.unwrap());
                                        } else {
                                            actions.insert(target_index - 1, dropped_container.unwrap());
                                        }
                                        new_actions.set(actions);
                                        dragged_sequential_container_index.set(None);
                                    },
                                    ondragover: move |event| {
                                        let target_index = sequential_index;
                                        if let Some(source_index) = dragged_sequential_container_index() {
                                            if target_index == source_index {
                                                return;
                                            }
                                            if target_index == source_index + 1 {
                                                return;
                                            }
                                        }
                                        event.prevent_default();
                                    },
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
                                        "data-testid": "button-add-parallel-action",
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
                                "data-testid": "button-add-sequential-action",
                                {t!("EditRoutine_AddSequentialAction")}
                            }
                        }
                    }
                    button {
                        class: "button primary-button",
                        r#type: "submit",
                        "data-testid": "button-save-routine",
                        {t!("EditRoutine_Save")}
                    }
                }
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

/// Renders a div which shows basic details of the given [Action] and provides buttons to edit or delete the action.
#[component]
fn ActionContainer(
    action: Action,
    sequential_index: usize,
    parallel_index: usize,
    actions_signal: Signal<Vec<Vec<Action>>>,
) -> Element {
    let mut edit_action_params_signal = use_context::<Signal<EditActionParameters>>();
    let action_label = ActionTypeWrapper::try_from(action.action_type.clone())
        .map(|action_type| action_type.get_label())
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

    let delete_dialog_params_initial = ConfirmDialogParams::new(
        t!("EditRoutine_DeleteActionPrompt").to_string(),
        EventHandler::new(delete_action),
    );
    let delete_dialog_params_signal = use_signal(|| delete_dialog_params_initial);

    rsx! {
        ConfirmDialog { parameters: delete_dialog_params_signal }
        div { class: "action-list-entry",
            div { {action_label} }
            button {
                class: "button button-small primary-button",
                r#type: "button",
                "data-testid": "button-edit-action",
                onclick: edit_action,
                {t!("EditRoutine_Edit")}
            }
            button {
                class: "button button-small button-red",
                "data-testid": "button-delete-action",
                r#type: "button",
                onclick: move |_| {
                    delete_dialog_params_signal().show.set(true);
                },
                {t!("EditRoutine_Delete")}
            }
        }
    }
}
