//! This module contains the configuration compare view component and helper functions needed by the view.

use crate::backend::communication::configuration::get_config_devices_active;
use crate::backend::communication::notifications::get_notification_targets_from_esp;
use crate::backend::communication::routines::get_routines_from_esp;
use crate::backend::persistency::device_config::{
    get_device_config_or_default, get_device_configs_from_context,
};
use crate::backend::persistency::esp::{get_esps_from_context, Esp};
use crate::backend::persistency::initialization::is_storage_loaded;
use crate::backend::persistency::notifications::{
    get_notification_targets_from_context, get_notification_targets_or_default,
};
use crate::backend::persistency::routine::{get_routines, get_routines_from_context};
use crate::components::error_handling::{render_error_view, render_load_screen};
use aqlib::schemas::devices::Devices;
use aqlib::schemas::notification::NotificationTargets;
use aqlib::schemas::routine::Routine;
use dioxus::prelude::*;
use rust_i18n::t;
use serde::{Deserialize, Serialize};
use similar::{ChangeTag, TextDiff};
use std::collections::HashMap;
use std::str::FromStr;
use strum_macros::EnumString;

/// Contains identifiers for the different types of configurations used for an ESP.
#[derive(EnumString, Clone, Copy)]
pub enum ConfigurationType {
    Devices,
    NotificationTargets,
    Routines,
}

impl ConfigurationType {
    pub async fn get_config_from_esp(
        &self,
        esp_id: String,
        esps_signal: Signal<HashMap<String, Esp>>,
    ) -> Result<String, String> {
        match self {
            ConfigurationType::Devices => get_config_devices_active(esp_id, esps_signal)
                .await
                .and_then(deserialize_config),
            ConfigurationType::NotificationTargets => {
                get_notification_targets_from_esp(&esp_id, esps_signal)
                    .await
                    .map_err(|err| err.to_string())
                    .and_then(deserialize_config)
            }
            ConfigurationType::Routines => get_routines_from_esp(&esp_id, esps_signal)
                .await
                .and_then(deserialize_config),
        }
    }
    pub fn get_config_stored_in_app(
        &self,
        esp_id: String,
        devices_signal: Signal<HashMap<String, Devices>>,
        notification_targets_signal: Signal<HashMap<String, NotificationTargets>>,
        routines_signal: Signal<HashMap<String, Vec<Routine>>>,
    ) -> Result<String, String> {
        match self {
            ConfigurationType::Devices => {
                let config = get_device_config_or_default(&esp_id, &devices_signal);
                return deserialize_config(config);
            }
            ConfigurationType::NotificationTargets => {
                let config =
                    get_notification_targets_or_default(&esp_id, &notification_targets_signal);
                return deserialize_config(config);
            }
            ConfigurationType::Routines => {
                let config = get_routines(&esp_id, &routines_signal);
                return deserialize_config(config);
            }
        }
    }
    pub fn get_label(&self) -> String {
        match self {
            ConfigurationType::Devices => t!("ConfigCompare_Devices").to_string(),
            ConfigurationType::NotificationTargets => {
                t!("ConfigCompare_NotificationTargets").to_string()
            }
            ConfigurationType::Routines => t!("ConfigCompare_Routines").to_string(),
        }
    }
}

fn deserialize_config<T: Serialize + for<'a> Deserialize<'a>>(config: T) -> Result<String, String> {
    serde_json::to_string_pretty(&config)
        .map_err(|err| t!("ConfigCompare_ErrorDeserializingConfig", message = err).to_string())
}

/// Renders a view allowing to compare a configuration (devices, notification targets, routines) active on an ESP with the version stored in the app.
/// * `esp_id` The id of the [Esp] of which the configuration shall be shown
/// * `config_type` The
#[component]
pub fn ConfigCompareView(esp_id: String, config_type: String) -> Element {
    let esp_id_signal = use_signal(|| esp_id);
    let mut config_from_esp: Signal<Option<Result<String, String>>> = use_signal(|| None);
    let config_type_parsed = ConfigurationType::from_str(&config_type);
    if config_type_parsed.is_err() {
        return render_error_view(t!("ConfigCompare_ConfigTypeNotExisting").to_string());
    }
    if !is_storage_loaded() {
        return render_load_screen();
    }

    let esps_signal = get_esps_from_context();
    let devices_signal = get_device_configs_from_context();
    let notification_targets_signal = get_notification_targets_from_context();
    let routines_signal = get_routines_from_context();

    use_effect(move || {
        spawn(async move {
            dioxus::logger::tracing::info!("Getting config from esp");
            let result = config_type_parsed
                .unwrap()
                .get_config_from_esp(esp_id_signal(), esps_signal)
                .await;
            config_from_esp.set(Some(result));
        });
    });

    let config_from_app = config_type_parsed.unwrap().get_config_stored_in_app(
        esp_id_signal(),
        devices_signal,
        notification_targets_signal,
        routines_signal,
    );
    if config_from_esp().is_none() {
        return render_load_screen();
    }
    if let Some(Err(err)) = config_from_esp() {
        return render_error_view(
            t!("ConfigCompare_ErrorLoadingConfigFromEsp", message = err).to_string(),
        );
    }
    if let Err(err) = config_from_app {
        return render_error_view(err);
    }
    return render_view(
        esp_id_signal(),
        config_type_parsed.unwrap(),
        config_from_esp().unwrap().unwrap(),
        config_from_app.unwrap(),
    );
}

fn render_view(
    esp_id: String,
    config_type: ConfigurationType,
    config_on_esp: String,
    config_in_app: String,
) -> Element {
    let diff = TextDiff::from_lines(&config_on_esp, &config_in_app);
    rsx! {
        div { class: "view-container",

            div { class: "view-content form-content",
                label { class: "view-heading-label", {t!("ConfigCompare_ConfigurationCompare")} }
                span { class: "text-diff-container",
                    for change in diff.iter_all_changes() {
                        match change.tag() {
                            ChangeTag::Equal => rsx! {
                                div { class: "text-diff", {change.as_str()} }
                            },
                            ChangeTag::Delete => rsx! {
                                div { class: "text-diff text-diff-delete", {change.as_str()} }
                            },
                            ChangeTag::Insert => rsx! {
                                div { class: "text-diff text-diff-insert", {change.as_str()} }
                            },
                        }
                    }
                }
            }
        }
    }
}
