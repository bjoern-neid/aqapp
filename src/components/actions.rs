//! This module contains the actions view component and helper functions needed by the view.

use crate::backend::communication::actions::run_actions;
use crate::backend::communication::configuration::get_config_devices;
use crate::backend::error_handling::UserError;
use crate::backend::persistency::esp::{get_esps_from_context, Esp};
use crate::components::error_handling::{
    render_errors, render_loading_indicator, render_request_result,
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
    let esps_signal = get_esps_from_context();
    let selected_esp: Signal<Option<Esp>> = use_signal(|| None);
    let mut custom_errors: Signal<Vec<String>> = use_signal(Vec::new);
    let action_validation_errors: Signal<Vec<String>> = use_signal(Vec::new);
    let mut request_result: Signal<Option<Result<String, UserError>>> = use_signal(|| None);
    let mut is_action_running = use_signal(|| false);
    let valid_action_to_run: Signal<Option<Action>> = use_signal(|| None);

    let run_action = move |_| {
        request_result.set(None);
        custom_errors.set(Vec::new());
        let mut errors: Vec<String> = Vec::new();
        if selected_esp().is_none() {
            errors.push(t!("Actions_ErrorNoEspSelected").to_string());
            custom_errors.set(errors);
            return Ok(());
        }
        match valid_action_to_run() {
            Some(action) => {
                is_action_running.set(true);
                spawn(async move {
                    let run_action_result =
                        run_actions(&selected_esp().unwrap().id, &action, esps_signal).await;
                    request_result.set(Some(
                        run_action_result.map(|_ok| t!("Actions_RunningSuccessful").to_string()),
                    ));

                    is_action_running.set(false);
                });
                Ok(())
            }
            None => {
                errors.extend(action_validation_errors());
                custom_errors.set(errors);
                Ok(())
            }
        }
    };

    use_effect(move || {
        if let Some(esp) = selected_esp() {
            spawn(async move {
                let _ = get_config_devices(esp.id, esps_signal).await; // get config on start of ActionView
            });
        }
    });

    rsx! {
        div { class: "view-container",

            div { class: "view-content form-content",
                label { class: "view-heading-label", {t!("Actions_RunActions")} }

                {
                    render_loading_indicator(
                        is_action_running(),
                        t!("Actions_RunningAction").as_ref(),
                    )
                }
                {render_errors(custom_errors())}
                {render_request_result(request_result)}

                EspSelect { selected_esp }

                if let Some(esp) = selected_esp() {
                    EditActionInput {
                        action_to_edit: Action::default(),
                        valid_action_signal: valid_action_to_run,
                        esp_id: esp.id.clone(),
                        errors_signal: action_validation_errors,
                        is_parallel_action: false,
                    }
                }

                button { onclick: run_action, class: "button start-button", "Run Action" }
            }
        }
    }
}
