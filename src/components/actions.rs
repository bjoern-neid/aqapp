//! This module contains the actions view component and helper functions needed only by the view.

use crate::backend::communication::actions::run_actions;
use crate::backend::communication::configuration::get_config_devices;
use crate::backend::persistency::esp::Esp;
use crate::components::error_handling::{
    render_errors, render_loading_indicator, render_success_message,
};
use crate::components::EditActionInput;
use crate::persistency::EspSelect;
use aqlib::schemas::action::Action;
use dioxus::hooks::*;
use dioxus::prelude::*;
use rust_i18n::t;
use std::result::Result::Ok;

/// Renders a view allowing to manually start actions.
#[component]
pub fn ActionsView() -> Element {
    let selected_esp: Signal<Option<Esp>> = use_signal(|| None);
    let mut custom_errors: Signal<Vec<String>> = use_signal(Vec::new);
    let mut success_message: Signal<Option<String>> = use_signal(|| None);
    let mut is_action_running = use_signal(|| false);
    let mut valid_action_to_run: Signal<Option<Action>> = use_signal(|| None);

    // Update success message after validating action
    use_effect(move || match valid_action_to_run() {
        Some(_) => success_message.set(Some(t!("Actions_ActionValid").to_string())),
        None => success_message.set(None),
    });

    let run_action = move |_| {
        success_message.set(None);
        let mut errors: Vec<String> = Vec::new();
        if selected_esp().is_none() {
            errors.push(t!("Actions_ErrorNoEspSelected").to_string());
            custom_errors.set(errors);
            return Ok(());
        }
        match valid_action_to_run() {
            Some(action) => {
                valid_action_to_run.set(None);
                is_action_running.set(true);
                spawn(async move {
                    match run_actions(&selected_esp().unwrap().id, &action).await {
                        Ok(_) => {
                            success_message.set(Some(t!("Actions_RunningSuccessful").to_string()))
                        }
                        Err(err) => {
                            errors.push(err.to_string());
                            custom_errors.set(errors)
                        }
                    }
                    is_action_running.set(false);
                });
                Ok(())
            }
            None => {
                errors.push(t!("Actions_ErrorValidateActionFirst").to_string());
                custom_errors.set(errors);
                Ok(())
            }
        }
    };

    use_effect(move || {
        if let Some(esp) = selected_esp() {
            spawn(async {
                let _ = get_config_devices(esp.id).await; // get config on start of ActionView
            });
        }
    });

    rsx! {
        div { class: "view-container",

            div { class: "view-content form-content",

                {
                    render_loading_indicator(
                        is_action_running(),
                        t!("Actions_RunningAction").as_ref(),
                    )
                }
                {render_success_message(success_message())}
                {render_errors(custom_errors())}

                EspSelect { selected_esp }

                if let Some(esp) = selected_esp() {
                    EditActionInput {
                        action_to_edit: Action::default(),
                        valid_action_signal: valid_action_to_run,
                        esp_id: esp.id.clone(),
                        errors_signal: custom_errors,
                        submit_label: t!("Actions_ValidateAction"),
                        is_parallel_action: false,
                    }
                }

                button { onclick: run_action, class: "button start-button", "Run Action" }
            }
        }
    }
}
