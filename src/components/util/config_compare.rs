//! This module contains the configuration compare view component and helper functions needed by the view.

use crate::Route;
use crate::backend::communication::configuration::get_config_devices_active;
use crate::backend::communication::notifications::get_notification_targets_from_esp;
use crate::backend::communication::routines::get_routines_from_esp;
use crate::backend::persistency::device_config::{
    get_device_config_or_default, get_device_configs_from_context,
};
use crate::backend::persistency::esp::{Esp, create_esp_label, get_esp, get_esps_from_context};
use crate::backend::persistency::global_signals::{
    InfoBannerParameters, disable_config_compare_for, get_esps_to_skip_config_compare,
};
use crate::backend::persistency::initialization::is_storage_loaded;
use crate::backend::persistency::notifications::{
    get_notification_targets_from_context, get_notification_targets_or_default,
};
use crate::backend::persistency::routine::{get_routines, get_routines_from_context};
use crate::components::error_handling::{
    render_error, render_load_screen, render_loading_indicator,
};
use crate::components::persistency::EspSelect;
use aqlib::schemas::devices::Devices;
use aqlib::schemas::notification::NotificationTargets;
use aqlib::schemas::routine::Routine;
use difference::{Changeset, Difference};
use dioxus::prelude::*;
use rust_i18n::t;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::str::FromStr;
use strum::IntoEnumIterator;
use strum_macros::{Display, EnumIter, EnumString};

/// Contains identifiers for the different types of configurations used for an ESP.
#[derive(EnumString, EnumIter, Clone, Copy, Display)]
pub enum ConfigurationType {
    Devices,
    NotificationTargets,
    Routines,
}

impl ConfigurationType {
    /// Returns the respective configuration currently active on the given ESP. An error message is returned if the config can not be retrieved.
    async fn get_config_from_esp(
        &self,
        esp_id: String,
        esps_signal: Signal<HashMap<String, Esp>>,
    ) -> Result<String, String> {
        match self {
            ConfigurationType::Devices => {
                let mut active_config = get_config_devices_active(esp_id, esps_signal).await?;
                sort_device_config_by_ids(&mut active_config);
                deserialize_config(active_config)
            }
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

    /// Returns the respective configuration stored in the app. An error message is returned if the config can not be retrieved.
    fn get_config_stored_in_app(
        &self,
        esp_id: String,
        devices_signal: Signal<HashMap<String, Devices>>,
        notification_targets_signal: Signal<HashMap<String, NotificationTargets>>,
        routines_signal: Signal<HashMap<String, Vec<Routine>>>,
    ) -> Result<String, String> {
        match self {
            ConfigurationType::Devices => {
                let mut config = get_device_config_or_default(&esp_id, &devices_signal);
                sort_device_config_by_ids(&mut config);
                deserialize_config(config)
            }
            ConfigurationType::NotificationTargets => {
                let config =
                    get_notification_targets_or_default(&esp_id, &notification_targets_signal);
                deserialize_config(config)
            }
            ConfigurationType::Routines => {
                let config = get_routines(&esp_id, &routines_signal);
                deserialize_config(config)
            }
        }
    }
    /// Returns a label describing the [ConfigurationType].
    fn get_label(&self) -> String {
        match self {
            ConfigurationType::Devices => t!("ConfigCompare_Devices").to_string(),
            ConfigurationType::NotificationTargets => {
                t!("ConfigCompare_NotificationTargets").to_string()
            }
            ConfigurationType::Routines => t!("ConfigCompare_Routines").to_string(),
        }
    }
    /// Returns the navigation target to the configuration view associated with the [ConfigurationType] and ESP id.
    pub fn get_configuration_view_route(&self, esp_id: String) -> NavigationTarget<String> {
        match self {
            ConfigurationType::Devices => Route::DeviceConfigView { esp_id }.into(),
            ConfigurationType::NotificationTargets => {
                Route::NotificationTargetsView { esp_id }.into()
            }
            ConfigurationType::Routines => Route::RoutinesView { esp_id }.into(),
        }
    }
    /// Returns the navigation target to the configuration compare view for the given ESP and configuration type.
    pub fn get_compare_view_route(&self, esp_id: String) -> NavigationTarget<String> {
        Route::ConfigCompareView {
            esp_id,
            config_type: self.to_string(),
        }
        .into()
    }
}

/// Sorts the devices in each category by their id.
/// This is necessary to compare device configs since the active config on the ESP might use a different order than the uploaded version.
fn sort_device_config_by_ids(device_config: &mut Devices) {
    device_config.simple_pumps.sort_by_key(|device| device.id);
    device_config.demultiplexers.sort_by_key(|device| device.id);
    device_config.ds18b20.sort_by_key(|device| device.id);
    device_config.simple_sensors.sort_by_key(|device| device.id);
    device_config.tds_sensors.sort_by_key(|device| device.id);
    device_config.aqlight.sort_by_key(|device| device.id);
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
    let config_type_parsed = ConfigurationType::from_str(&config_type).ok();
    if !is_storage_loaded() {
        return render_load_screen();
    }

    let esps_signal = get_esps_from_context();
    let esp = get_esp(&esp_id, esps_signal);
    return render_view(esp, config_type_parsed);
}

fn render_view(esp: Option<Esp>, config_type: Option<ConfigurationType>) -> Element {
    let config_type_signal = use_signal(|| config_type);
    let esp_signal: Signal<Option<Esp>> = use_signal(|| esp);

    let mut diff: Signal<Option<Changeset>> = use_signal(|| None);

    let esps_signal = get_esps_from_context();
    let devices_signal = get_device_configs_from_context();
    let notification_targets_signal = get_notification_targets_from_context();
    let routines_signal = get_routines_from_context();
    let skip_compare_esps = get_esps_to_skip_config_compare();

    let mut is_loading = use_signal(|| false);
    let mut error: Signal<Option<String>> = use_signal(|| None);
    let router = router();

    use_effect(move || {
        let esp = esp_signal();
        let config_type = config_type_signal();
        error.set(None);
        diff.set(None);
        if esp.is_none() || config_type.is_none() {
            return;
        }

        let config_in_app = config_type.unwrap().get_config_stored_in_app(
            esp.clone().unwrap().id,
            devices_signal,
            notification_targets_signal,
            routines_signal,
        );

        spawn(async move {
            is_loading.set(true);
            dioxus::logger::tracing::info!("Getting config from esp");
            let esp_id = esp.unwrap().id;
            let config_on_esp = config_type
                .unwrap()
                .get_config_from_esp(esp_id.clone(), esps_signal)
                .await;
            if let Err(err) = config_in_app {
                error.set(Some(err));
            } else if let Err(err) = config_on_esp {
                error.set(Some(err));
            } else {
                let new_diff =
                    Changeset::new(&config_on_esp.unwrap(), &config_in_app.unwrap(), "\n");

                diff.set(Some(new_diff));
                // Do not show notification for ESPs manually compared before.
                disable_config_compare_for(esp_id.clone(), config_type.unwrap(), skip_compare_esps);
            }

            is_loading.set(false);
        });
    });

    let go_to_config_view = move |_| {
        let current_config_type = config_type_signal();
        let current_esp = esp_signal();
        if current_config_type.is_none() || current_esp.is_none() {
            return;
        }
        let config_view = current_config_type
            .unwrap()
            .get_configuration_view_route(current_esp.unwrap().id);
        router.push(config_view);
    };

    rsx! {
        div { class: "view-container",

            div { class: "view-content form-content",
                label { class: "view-heading-label", {t!("ConfigCompare_ConfigurationCompare")} }
                EspSelect { selected_esp: esp_signal }
                ConfigTypeSelect { selected_type: config_type_signal }
                {render_loading_indicator(is_loading(), t!("ConfigCompare_Loading").as_ref())}
                {render_error(error())}
                if let Some(current_diff) = diff.read().as_ref() {
                    span {
                        class: "text-diff-container",
                        "data-testid": "text-config-compare-diff",
                        for change in current_diff.diffs.iter().to_owned() {
                            match change {
                                Difference::Same(text) => rsx! {
                                    div { class: "text-diff", {text.clone()} }
                                },
                                Difference::Rem(text) => rsx! {
                                    div { class: "text-diff text-diff-delete", {text.clone()} }
                                },
                                Difference::Add(text) => rsx! {
                                    div { class: "text-diff text-diff-insert", {text.clone()} }
                                },
                            }
                        }
                    }
                    button {
                        class: "button primary-button",
                        onclick: go_to_config_view,
                        "data-testid": "button-config-compare-go-to-config-view",
                        {
                            t! {
                                "ConfigCompare_GoToConfigurationView"
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Renders a select allowing to select a [ConfigurationType].
#[component]
fn ConfigTypeSelect(selected_type: Signal<Option<ConfigurationType>>) -> Element {
    let initially_selected_id = selected_type()
        .map(|config_type| config_type.to_string())
        .unwrap_or("default".to_string());
    rsx! {
        label { class: "input-label", {t!("ConfigCompare_ConfigurationType")} }
        select {
            "data-testid": "select-configuration-type",
            onchange: move |event| {
                let selected = event.value();
                let config_type = ConfigurationType::from_str(&selected).ok();
                selected_type.set(config_type);
            },
            option {
                value: "default",
                "data-testid": "option-configuration-type-none",
                {t!("ConfigCompare_SelectConfigurationType")}
            }
            {
                ConfigurationType::iter()
                    .map(|config_type| {
                        let type_id = config_type.to_string();
                        let type_label = config_type.get_label();
                        rsx! {
                            option {
                                key: "{type_id}",
                                value: "{type_id}",
                                initial_selected: "{initially_selected_id == *type_id}",
                                "data-testid": "option-configuration-type-".to_string() + &type_id,
                                "{type_label}"
                            }
                        }
                    })
            }
        }
    }
}

/// Returns a message stating that the config version stored on the given ESP is different from the version in the app.
pub fn create_config_version_compare_message(esp: &Esp, config_type: ConfigurationType) -> String {
    let esp_label = create_esp_label(esp);
    t!(
        "ConfigCompare_ConfigVersionsDiffer",
        config_type = config_type.get_label().to_ascii_lowercase(),
        esp = esp_label,
    )
    .to_string()
}

/// Shows an info banner indicating the given ESP's active configuration differs from the version in the app.
pub fn show_config_compare_info_banner(
    esp: &Esp,
    config_type: ConfigurationType,
    mut info_banner_params_signal: Signal<InfoBannerParameters>,
) {
    let compare_msg = create_config_version_compare_message(esp, config_type);
    let navigation_target = config_type.get_compare_view_route(esp.id.clone());
    info_banner_params_signal.set(InfoBannerParameters::new_with_navigation_target(
        compare_msg,
        navigation_target,
    ));
}
