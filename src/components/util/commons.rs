//! This module contains common reusable UI components.

use crate::components::error_handling::render_error;
use dioxus::prelude::*;
use num_traits::Num;
use rust_i18n::t;
use serde::{Deserialize, Serialize};
use std::any::type_name;
use std::str::FromStr;

/// A component showing a simple checkbox.
/// * `checked` - [Signal] containing whether the box is currently checked.
/// * `label` - The label shown next to the checkbox.
#[component]
pub fn Checkbox(checked: Signal<bool>, label: String) -> Element {
    rsx! {
        CheckboxWithTestId { checked, label, test_id: None }
    }
}

/// A component showing a simple checkbox.
/// * `checked` - [Signal] containing whether the box is currently checked.
/// * `label` - The label shown next to the checkbox.
/// * `test_id` - The data-testid attribute for the checkbox.
#[component]
pub fn CheckboxWithTestId(
    checked: Signal<bool>,
    label: String,
    test_id: Option<String>,
) -> Element {
    let checkbox_id = "checkbox-".to_string() + &label;
    rsx! {
        div { class: "checkbox-container",
            input {
                id: checkbox_id.clone(),
                r#type: "checkbox",
                checked: checked(),
                "data-testid": test_id,
                onchange: move |event| {
                    let is_checked = event.parsed::<bool>().ok().unwrap();
                    checked.set(is_checked);
                },
            }
            label { r#for: checkbox_id.clone(), {label} }
        }
    }
}

/// A component showing a multi line text input used to edit JSON strings.
/// * `initial_value` The value which shall be edited in JSON format.
/// * `valid_value` [Signal] containing the valid value parsed from the edited JSON string. Must contain [None] when being passed to the component.
/// * `errors` [Signal] that will be appended with validation errors if the JSON string can not be converted to the value.
/// * `show_editor` [Signal] which contains a bool whether to show the editor - used for switching between GUI and JSON editor.
#[component]
pub fn JsonEditor<T: Serialize + for<'a> Deserialize<'a> + PartialEq + 'static>(
    initial_value: T,
    valid_value: Signal<Option<T>>,
    show_editor: Signal<bool>,
) -> Element {
    let type_name = type_name::<T>();
    let initial_json = serde_json::to_string_pretty(&initial_value).unwrap_or_default();
    let mut json_string = use_signal(|| initial_json);
    let mut error_signal: Signal<Option<String>> = use_signal(|| None);

    let discard = move |_| {
        error_signal.set(None);
        show_editor.set(false);
    };
    let discard_dialog_params_initial = ConfirmDialogParams::new(
        t!("JsonEditor_DiscardPrompt").to_string(),
        EventHandler::new(discard),
    );
    let discard_dialog_params = use_signal(|| discard_dialog_params_initial);

    // Reset valid value signal after view is rendered
    use_effect(move || {
        valid_value.set(None);
    });

    rsx! {
        {render_error(error_signal())}
        textarea {
            class: "multi-line-text-input",
            rows: 10,
            cols: 100,
            oninput: move |event| {
                json_string.set(event.value());
            },
            "data-testid": "input-json-editor-json",
            {json_string()}
        }
        div { class: "horizontal-container",
            button {
                class: "button primary-button",
                r#type: "button",
                onclick: move |_| {
                    match serde_json::from_str::<T>(&json_string()) {
                        Ok(value) => {
                            error_signal.set(None);
                            valid_value.set(Some(value))
                        }
                        Err(err) => {
                            let error = t!(
                                "JsonEditor_ErrorJsonCanNotBeConvertedToType", type_name = type_name,
                                message = err.to_string()
                            )
                                .to_string();
                            error_signal.set(Some(error));
                        }
                    }
                },
                "data-testid": "button-json-editor-switch-to-gui-editor",
                {t!("EditRoutine_SwitchToGraphicalEditor")}
            }
            ConfirmDialog { parameters: discard_dialog_params }
            button {
                class: "button button-red",
                r#type: "button",
                onclick: move |_| {
                    discard_dialog_params().show.set(true);
                },
                "data-testid": "button-json-editor-discard",
                {t!("EditRoutine_DiscardChanges")}
            }
        }
    }
}

/// Properties used as input for a [ConfirmDialog]
#[derive(Clone, PartialEq, Default)]
pub struct ConfirmDialogParams {
    pub text: Signal<String>,
    pub show: Signal<bool>,
    pub on_confirm: Signal<EventHandler>,
}

impl ConfirmDialogParams {
    /// Constructs a new instance for a dialog which does nothing when confirming the action.
    /// Respective parameters shall be set manually later.
    /// This function uses hooks to construct [Signal]s. It must not be called inside another hook like [use_signal].
    pub fn new(text: String, on_confirm: EventHandler) -> Self {
        Self {
            text: use_signal(|| text),
            show: use_signal(|| false),
            on_confirm: use_signal(|| on_confirm),
        }
    }
}

/// Renders a confirmation dialog which disables all other inputs while being shown.
/// In order to be shown `parameters.show` must be set to true.
/// The provided [EventHandler] is executed when the user clicks confirm.
/// In any case the dialog is hidden again after the user makes a choice.
#[component]
pub fn ConfirmDialog(parameters: Signal<ConfirmDialogParams>) -> Element {
    let params = parameters();
    rsx! {
        if (params.show)() {
            div { class: "priority-background" }
            div { class: "dialog-container",
                span { class: "show-line-breaks", {params.text} }
                div { class: "horizontal-container",
                    button {
                        r#type: "button",
                        class: "button button-red button-small",
                        onclick: move |_| {
                            (params.on_confirm)().call(());
                            hide_confirm_dialog(parameters);
                        },
                        "data-testid": "button-confirm-dialog-yes",
                        {t!("Commons_Yes")}
                    }
                    button {
                        r#type: "button",
                        class: "button primary-button button-small",
                        onclick: move |_| {
                            hide_confirm_dialog(parameters);
                        },
                        "data-testid": "button-confirm-dialog-no",
                        {t!("Commons_No")}
                    }
                }
            }
        }
    }
}

fn hide_confirm_dialog(parameters: Signal<ConfirmDialogParams>) {
    parameters().show.set(false);
}

/// Renders a slider which allows selecting the given numeric range.
/// * `value` [Signal] containing the currently selected value.
#[component]
pub fn RangeSlider<T: Num + PartialOrd + Copy + FromStr + IntoAttributeValue + 'static>(
    value: Signal<T>,
    min: T,
    max: T,
) -> Element {
    rsx! {
        div { class: "bordered-container bordered-container-primary",
            input {
                r#type: "range",
                "data-testid": "range-slider",
                min,
                max,
                step: 1,
                value: value(),
                oninput: move |event| {
                    let new_value = event.parsed::<T>().unwrap_or(min);
                    value.set(new_value);
                },
            }
            input {
                value: value(),
                min,
                "data-testid": "range-slider-input",
                max,
                step: 1,
                oninput: move |event| {
                    let new_value = event.parsed::<T>().unwrap_or(min);
                    if new_value >= min && new_value <= max {
                        value.set(new_value);
                    } else {
                        value.set(min);
                    }
                },
            }
        }
    }
}
