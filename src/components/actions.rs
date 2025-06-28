//! This module contains the actions view component and helper functions needed only by the view.

use crate::backend::communication::actions::run_actions;
use crate::backend::communication::configuration::get_config_devices;
use crate::backend::persistency::esp::Esp;
use crate::components::error_handling::render_errors;
use crate::persistency::EspSelect;
use dioxus::hooks::*;
use dioxus::prelude::*;
use dioxus::Ok;
use rust_i18n::t;

/// Renders a view allowing to manually start actions.
#[component]
pub fn ActionsView() -> Element {
    let mut ml_input = use_signal(|| "".to_string());
    let ml_input_clone = ml_input.clone();

    let mut id_input = use_signal(|| "".to_string());
    let id_input_clone = id_input.clone();

    let selected_esp: Signal<Option<Esp>> = use_signal(|| None);
    let mut custom_errors: Signal<Vec<String>> = use_signal(Vec::new);

    let run_action = move |_| {
        custom_errors.set(Vec::new());
        if selected_esp().is_none() {
            let mut errors = custom_errors();
            errors.push(t!("Actions_ErrorNoEspSelected").to_string());
            custom_errors.set(errors);
            return Ok(());
        }
        let id: u16 = id_input_clone.to_string().parse()?;
        let ml: u16 = ml_input_clone.to_string().parse()?;
        spawn(async move {
            run_actions(selected_esp().unwrap().id, id, ml).await;
        });
        Ok(())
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

                {render_errors(custom_errors())}

                EspSelect { selected_esp }

                label { class: "input-label", "Input Pump Id and ml:" }
                input {
                    r#type: "text",
                    id: "user-input",
                    name: "ID",
                    placeholder: "Simple Pump ID",
                    value: "{id_input}",
                    oninput: move |event| { id_input.set(event.value()) },
                }
                input {
                    r#type: "text",
                    id: "user-input",
                    name: "ml",
                    placeholder: "Milliliter",
                    value: "{ml_input}",
                    oninput: move |event| { ml_input.set(event.value()) },
                }


                button { onclick: run_action, class: "button start-button", "Run Action" }
            }
        }
    }
}
