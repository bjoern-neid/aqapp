//! This module contains the navbar view component and helper functions needed by the view.

use crate::backend::persistency::global_signals::get_info_banner_parameters;
use crate::Route;
use dioxus::prelude::*;
use rust_i18n::t;

static ICON_BARS: Asset = asset!("/assets/bars-solid.svg");
static ICON_XMARK: Asset = asset!("/assets/square-xmark.svg");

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
                }

                h1 { class: "navbar-item", "AQapp" }

                button {
                    class: "button primary-button navbar-item",
                    onclick: move |_| {
                        if router.can_go_back() {
                            router.go_back();
                        }
                    },
                    "<"
                }

                Link { class: "navbar-item", to: Route::MenuView, id: "home", "〽️" }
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
                }
            }
            button { onclick: home, class: "button menu-button navbar-item", {t!("Navbar_Home")} }
            button { onclick: devices, class: "button menu-button navbar-item",
                {t!("Navbar_MyDevices")}
            }
            button {
                onclick: device_config,
                class: "button menu-button navbar-item",
                {t!("Navbar_DeviceConfig")}
            }
            button {
                onclick: config_compare,
                class: "button menu-button navbar-item",
                {t!("Navbar_ConfigCompare")}
            }
            button { onclick: loadCfg, class: "button menu-button navbar-item",
                {t!("Navbar_LoadConfigFile")}
            }
            button { onclick: actions, class: "button menu-button navbar-item", {t!("Navbar_Actions")} }
            button { onclick: aquariums, class: "button menu-button navbar-item",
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
    rsx! {
        if let Some(text) = parameters().text {
            div { class: "msg info-msg info-banner-container",
                span { class: "show-line-breaks", {text} }
                img {
                    class: "button navbar-item",
                    src: ICON_XMARK,
                    onclick: move |_| {
                        let mut params = parameters();
                        params.text = None;
                        parameters.set(params);
                    },
                }
            }
        }
        Outlet::<Route> {}
    }
}
