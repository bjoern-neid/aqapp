//! This module contains global signals which are used throughout the app. They are not necessarily persistent across application restarts.

use dioxus::hooks::{use_context, use_context_provider, use_signal};
use dioxus::signals::Signal;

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
