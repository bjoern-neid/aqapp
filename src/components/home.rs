//! This module contains the home view component and helper functions needed by the view.

use crate::{Route, APP_ICON};
use dioxus::prelude::*;
use rust_i18n::t;

/// Renders the home view shown when opening the app.
#[component]
pub fn MenuView() -> Element {
    let router = router();
    let devices = move |_| {
        router.push(Route::DevicesView);
    };
    let device_config = move |_| {
        router.push(Route::DeviceConfigView {
            esp_id: "default".to_string(),
        });
    };
    let config_compare = move |_| {
        router.push(Route::ConfigCompareView {
            esp_id: "default".to_string(),
            config_type: "default".to_string(),
        });
    };
    let loadCfg = move |_| {
        router.push(Route::LoadConfig);
    };
    let actions = move |_| {
        router.push(Route::ActionsView);
    };
    let aquariums = move |_| {
        router.push(Route::AquariumsView);
    };

    rsx! {

        div { id: "logo",
            img { src: APP_ICON }
        }
        div { id: "MenuButtons",
            button {
                onclick: devices,
                class: "button menu-button",
                "data-testid": "button-home-esps",
                {t!("Navbar_MyDevices")}
            }
            button {
                onclick: device_config,
                class: "button menu-button",
                "data-testid": "button-home-device-config",
                {t!("Navbar_DeviceConfig")}
            }
            button {
                onclick: config_compare,
                class: "button menu-button",
                "data-testid": "button-home-config-compare",
                {t!("Navbar_ConfigCompare")}
            }
            button {
                onclick: loadCfg,
                class: "button menu-button",
                "data-testid": "button-home-load-config",
                {t!("Navbar_LoadConfigFile")}
            }
            button { onclick: actions, class: "button menu-button", {t!("Navbar_Actions")} }
            button {
                onclick: aquariums,
                class: "button menu-button",
                "data-testid": "button-home-aquariums",
                {t!("Navbar_Aquariums")}
            }
        }
    }
}
