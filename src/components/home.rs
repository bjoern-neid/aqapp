use crate::Route;
use dioxus::prelude::*;
use rust_i18n::t;

static ICON: Asset = asset!("/assets/AQ_Logo.png", ImageAssetOptions::new().with_avif());

#[component]
pub fn MenuView() -> Element {
    let router = router();
    let connect = move |evt| {
        router.push(Route::Connect);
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

        div{ id: "logo",
             img {  src: ICON}
            }
        div {   id:"MenuButtons",
                button { onclick: connect, class: "button menu-button", {t!("Navbar_ConnectToDevice")}}
                button { onclick: loadCfg, class: "button menu-button", {t!("Navbar_LoadConfigFile")}}
                button { onclick: actions, class: "button menu-button", {t!("Navbar_Actions")}}
                button { onclick: aquariums, class: "button menu-button", {t!("Navbar_Aquariums")}}
            }
    }
}
