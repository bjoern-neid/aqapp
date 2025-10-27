//! This module contains the load config view component and helper functions needed by the view.

use crate::backend::communication::configuration::load_config;
use crate::backend::persistency::esp::{get_esps_from_context, Esp};
use crate::components::error_handling::render_errors;
use crate::components::persistency::EspSelect;
use dioxus::prelude::*;
use rust_i18n::t;

/// Renders a view which allows uploading a device configuration to an [Esp] via a JSON file.
#[component]
pub fn LoadConfig() -> Element {
    let esps_signal = get_esps_from_context();
    let selected_esp: Signal<Option<Esp>> = use_signal(|| None);
    let mut config_input = use_signal(|| "".to_string());
    let mut custom_errors: Signal<Vec<String>> = use_signal(Vec::new);
    let loadCfg = move |_| {
        custom_errors.set(Vec::new());
        if selected_esp().is_none() {
            let mut errors = custom_errors();
            errors.push(t!("LoadConfig_ErrorNoEspSelected").to_string());
            custom_errors.set(errors);
            return;
        }
        spawn(async move {
            load_config(
                config_input.to_string(),
                selected_esp().unwrap(),
                esps_signal,
            )
            .await;
        });
    };
    rsx! {

        div { class: "view-container",
            div { class: "view-content form-content",
                label { class: "view-heading-label", {t!("LoadConfig_LoadConfigFile")} }

                {render_errors(custom_errors())}

                EspSelect { selected_esp }

                label { class: "input-label", "Choose a config file:" }
                input {
                    class: "file-input",
                    r#type: "file",
                    accept: ".json",
                    multiple: false,
                    onchange: move |evt| {
                        async move {
                            if let Some(file_engine) = evt.files() {
                                let files = file_engine.files();
                                for file_name in &files {
                                    if let Some(file) = file_engine.read_file_to_string(file_name).await
                                    {
                                        config_input.set(file.to_string());
                                    }
                                }
                            }
                        }
                    },

                }
                button {
                    onclick: loadCfg,
                    class: "button primary-button",
                    "data-testid": "button-load-config-upload",
                    "Upload Config"
                }
            }
        }
    }
}
