//! This module contains the home view component and helper functions needed by the view.

use crate::{Route, APP_ICON};
use dioxus::prelude::*;
use rust_i18n::t;

/// Renders the home view shown when opening the app.
#[component]
pub fn MenuView() -> Element {
    let router = router();
    let devices = move |_evt| {
        router.push(Route::DevicesView);
    };
    let loadCfg = move |_evt| {
        router.push(Route::LoadConfig);
    };
    let actions = move |_evt| {
        router.push(Route::ActionsView);
    };
    let aquariums = move |_evt| {
        router.push(Route::AquariumsView);
    };

    rsx! {

        div { id: "logo",
            img { src: APP_ICON }
        }
        div { id: "MenuButtons",
            button { onclick: devices, class: "button menu-button", {t!("Navbar_MyDevices")} }
            button { onclick: loadCfg, class: "button menu-button", {t!("Navbar_LoadConfigFile")} }
            button { onclick: actions, class: "button menu-button", {t!("Navbar_Actions")} }
            button { onclick: aquariums, class: "button menu-button", {t!("Navbar_Aquariums")} }
        }
    }
}
