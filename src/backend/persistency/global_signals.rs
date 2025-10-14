//! This module contains global signals which are used throughout the app. They are not necessarily persistent across application restarts.

use crate::components::config_compare::ConfigurationType;
use crate::components::persistency::EspSelect;
use dioxus::hooks::{use_context, use_context_provider, use_signal};
use dioxus::prelude::NavigationTarget;
use dioxus::signals::{Readable, Signal, Writable};
use rust_i18n::t;
use std::collections::BTreeSet;

/// Parameters used to display a info banner shown in the currently opened view
#[derive(Default, Clone, PartialEq)]
pub struct InfoBannerParameters {
    pub text: Option<String>,
    pub navigation_target: Option<NavigationTarget<String>>,
    pub navigation_button_text: Option<String>,
}

impl InfoBannerParameters {
    /// Creates a new instance to only show a text. A navigation target is not linked to the banner.
    pub fn new(text: String) -> Self {
        Self {
            text: Some(text),
            navigation_target: None,
            navigation_button_text: None,
        }
    }

    /// Creates a new instance which shows the given text and a button to navigate to the given navigation target.
    pub fn new_with_navigation_target(
        text: String,
        navigation_target: NavigationTarget<String>,
    ) -> Self {
        Self {
            text: Some(text),
            navigation_target: Some(navigation_target),
            navigation_button_text: Some(t!("InfoBanner_ShowText").to_string()),
        }
    }
}

/// Must be called once at startup to initialize the global signal used to store the content of the currently shown info banner
pub fn init_info_banner_parameters() {
    let initial_signal = use_signal(InfoBannerParameters::default);
    use_context_provider(|| initial_signal);
}

/// Returns a signal which can be used to read and update the currently shown info banner
pub fn get_info_banner_parameters() -> Signal<InfoBannerParameters> {
    use_context::<Signal<InfoBannerParameters>>()
}

/// Struct which contains the ids of ESP for which a specific configuration (devices, notification target, routines) active on the ESP shall not be compared to the version stored in the app
#[derive(Default, Clone, PartialEq)]
pub struct EspSkipConfigCompare {
    pub skip_device_config_esps: Signal<BTreeSet<String>>,
    pub skip_notification_target_config_esps: Signal<BTreeSet<String>>,
    pub skip_routine_config_esps: Signal<BTreeSet<String>>,
}

/// Must be called once at startup to initialize the global signal used to store the the ESPs for which configuration compare shall be skipped
pub fn init_skip_config_compare() {
    let initial_value = EspSkipConfigCompare::default;
    let initial_signal = use_signal(initial_value);
    use_context_provider(|| initial_signal);
}

/// Returns a signal which can be used to read and update the ESPs for which config compare shall be skipped.
/// The signal is reset on each reload of the app. Values are not stored persistently.
pub fn get_esps_to_skip_config_compare() -> Signal<EspSkipConfigCompare> {
    use_context::<Signal<EspSkipConfigCompare>>()
}

/// Disables configuration compare for the given ESP id and configuration type
pub fn disable_config_compare_for(
    esp_id: String,
    config_type: ConfigurationType,
    signal: Signal<EspSkipConfigCompare>,
) {
    let mut skipped_esps = get_esps_to_skip_signal(config_type, signal);
    let mut skipped_esp_ids = skipped_esps.peek().clone();
    skipped_esp_ids.insert(esp_id);
    skipped_esps.set(skipped_esp_ids);
}

fn get_esps_to_skip_signal(
    config_type: ConfigurationType,
    signal: Signal<EspSkipConfigCompare>,
) -> Signal<BTreeSet<String>> {
    match config_type {
        ConfigurationType::Devices => signal().skip_device_config_esps,
        ConfigurationType::NotificationTargets => signal().skip_notification_target_config_esps,
        ConfigurationType::Routines => signal().skip_routine_config_esps,
    }
}

/// Enables configuration compare for the given ESP id and configuration type
pub fn enable_config_compare_for(
    esp_id: &str,
    config_type: ConfigurationType,
    signal: Signal<EspSkipConfigCompare>,
) {
    let mut skipped_esps = get_esps_to_skip_signal(config_type, signal);
    let mut skipped_esp_ids = skipped_esps.peek().clone();
    skipped_esp_ids.remove(esp_id);
    skipped_esps.set(skipped_esp_ids);
}
