//! This module contains global signals which are used throughout the app. They are not necessarily persistent across application restarts.

use dioxus::hooks::{use_context, use_context_provider, use_signal};
use dioxus::signals::Signal;
use std::collections::BTreeSet;

/// Parameters used to display a info banner shown in the currently opened view
#[derive(Default, Clone, PartialEq)]
pub struct InfoBannerParameters {
    pub text: Option<String>,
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
