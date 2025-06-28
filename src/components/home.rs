//! This module contains the home view component and helper functions needed only by the view.

use crate::Route;
use dioxus::prelude::*;
use rust_i18n::t;

static ICON: Asset = asset!("/assets/AQ_Logo.png", ImageAssetOptions::new().with_avif());

/// Renders the home view shown when opening the app.
#[component]
pub fn MenuView() -> Element {
    let router = router();
    let devices = move |evt| {
        router.push(Route::DevicesView);
    };
    let loadCfg = move |evt| {
        router.push(Route::LoadConfig);
    };
    let actions = move |evt| {
        router.push(Route::ActionsView);
    };
    let aquariums = move |evt| {
        router.push(Route::AquariumsView);
    };

    rsx! {

        div { id: "logo",
            img { src: ICON }
        }
        div { id: "MenuButtons",
            button { onclick: devices, class: "button menu-button", {t!("Navbar_MyDevices")} }
            button { onclick: loadCfg, class: "button menu-button", {t!("Navbar_LoadConfigFile")} }
            button { onclick: actions, class: "button menu-button", {t!("Navbar_Actions")} }
            button { onclick: aquariums, class: "button menu-button", {t!("Navbar_Aquariums")} }
        }
    }
}
