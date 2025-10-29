//! This module contains the navbar view component and helper functions needed by the view.

use crate::backend::persistency::global_signals::{
    get_info_banner_parameters, InfoBannerParameters,
};
use crate::Route;
use dioxus::prelude::*;
use rust_i18n::t;

static ICON_BARS: Asset = asset!("/assets/bars-solid.svg");
static ICON_XMARK: Asset = asset!("/assets/square-xmark.svg");
static ICON_ARROW_FROM_SQUARE: Asset = asset!("/assets/arrow-up-right-from-square.svg");
static ICON_BACKWARD: Asset = asset!("/assets/backward-solid.svg");
static ICON_HOME: Asset = asset!("/assets/house-solid.svg");

/*
 * When the Router component is rendered, it looks for an Outlet within it. If an Outlet is present, the current route is rendered inside it.
 * This allows us to wrap the rendered page with additional structural elements—in this case, the NavBar.
 * This enables flexible placement and customization of the rendered content.
 */

/// Renders the navbar present in each view of the app.
#[component]
pub fn NavBar() -> Element {
    let router = router();
    let mut navbar_expanded = use_signal(|| false);

    let mut toggle_expand_menu = move || navbar_expanded.set(!navbar_expanded());

    let home = move |_| {
        toggle_expand_menu();
        router.push(Route::MenuView);
    };
    let devices = move |_| {
        toggle_expand_menu();
        router.push(Route::DevicesView);
    };
    let device_config = move |_| {
        toggle_expand_menu();
        router.push(Route::DeviceConfigView {
            esp_id: "default".to_string(),
        });
    };
    let config_compare = move |_| {
        toggle_expand_menu();
        router.push(Route::ConfigCompareView {
            esp_id: "default".to_string(),
            config_type: "default".to_string(),
        });
    };
    let loadCfg = move |_| {
        toggle_expand_menu();
        router.push(Route::LoadConfig);
    };
    let actions = move |_| {
        toggle_expand_menu();
        router.push(Route::ActionsView);
    };
    let aquariums = move |_| {
        toggle_expand_menu();
        router.push(Route::AquariumsView);
    };

    rsx! {
        div { id: "title", class: "navbar",

            div { class: "navbar-items",

                img {
                    class: "button navbar-item",
                    src: ICON_BARS,
                    onclick: move |_| {
                        toggle_expand_menu();
                    },
                    "data-testid": "button-navbar-toggle-expand-menu",
                }

                h1 { class: "navbar-item", "AQapp" }

                img {
                    class: "button navbar-item",
                    src: ICON_BACKWARD,
                    onclick: move |_| {
                        if router.can_go_back() {
                            router.go_back();
                        }
                    },
                    "data-testid": "button-navbar-back",
                    title: t!("Navbar_GoBack").to_string(),
                }

                img {
                    class: "button navbar-item",
                    src: ICON_HOME,
                    onclick: move |_| {
                        router.push(Route::MenuView);
                    },
                    "data-testid": "button-navbar-home",
                    title: t!("Navbar_Home").to_string(),
                }
            }
        }
        if navbar_expanded() {
            div { class: "priority-background" }
        }
        div { class: if navbar_expanded() { "expand-menu expand-menu-open" } else { "expand-menu" },
            div { class: "navbar navbar-items",
                img {
                    class: "button navbar-item",
                    src: ICON_BARS,
                    onclick: move |_| {
                        toggle_expand_menu();
                    },
                    "data-testid": "button-expand-menu-toggle-expand-menu",
                }
            }
            button {
                onclick: home,
                class: "button menu-button navbar-item",
                "data-testid": "button-expand-menu-home",
                {t!("Navbar_Home")}
            }
            button {
                onclick: devices,
                class: "button menu-button navbar-item",
                "data-testid": "button-expand-menu-esps",
                {t!("Navbar_MyDevices")}
            }
            button {
                onclick: device_config,
                class: "button menu-button navbar-item",
                "data-testid": "button-expand-menu-device-config",
                {t!("Navbar_DeviceConfig")}
            }
            button {
                onclick: config_compare,
                class: "button menu-button navbar-item",
                "data-testid": "button-expand-menu-config-compare",
                {t!("Navbar_ConfigCompare")}
            }
            button {
                onclick: loadCfg,
                class: "button menu-button navbar-item",
                "data-testid": "button-expand-menu-load-config",
                {t!("Navbar_LoadConfigFile")}
            }
            button { onclick: actions, class: "button menu-button navbar-item", {t!("Navbar_Actions")} }
            button {
                onclick: aquariums,
                class: "button menu-button navbar-item",
                "data-testid": "button-expand-menu-aquariums",
                {t!("Navbar_Aquariums")}
            }
        }
        Outlet::<Route> {}
    }
}

/// Renders an info banner which is shown as a layout in any view
#[component]
pub fn InfoBanner() -> Element {
    let mut parameters = get_info_banner_parameters();
    let router = router();
    let mut hide_info_banner = move || {
        parameters.set(InfoBannerParameters::default());
    };

    rsx! {
        if let Some(text) = parameters().text {
            div { class: "msg info-msg info-banner-container",
                span { class: "show-line-breaks", {text} }
                if let (Some(navigate_button_text), Some(navigation_target)) = (
                    parameters().navigation_button_text,
                    parameters().navigation_target,
                )
                {
                    img {
                        class: "button",
                        src: ICON_ARROW_FROM_SQUARE,
                        onclick: move |_| {
                            hide_info_banner();
                            router.push(navigation_target.clone());
                        },
                        "data-testid": "button-info-banner-go-to-navigation-target",
                        title: navigate_button_text,
                    }
                }
                img {
                    class: "button",
                    src: ICON_XMARK,
                    onclick: move |_| {
                        hide_info_banner();
                    },
                    "data-testid": "button-info-banner-close",
                    title: t!("Navbar_Close").to_string(),
                }
            }
        }
        Outlet::<Route> {}
    }
}
