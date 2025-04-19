
use crate::Route;
use dioxus::prelude::*;
use rust_i18n::t;

static ICON: Asset = asset!("/assets/AQ_Logo.png", ImageAssetOptions::new().with_avif());

#[component]
pub fn MenuView() -> Element {
    let router = router();
    let connect = move |evt| { router.push(Route::Connect); };
    let loadCfg = move |evt| { router.push(Route::LoadConfig); };
    let actions = move |evt| { router.push(Route::ActionsView); };
    let aquariums = move |evt| { router.push(Route::AquariumsView); };

    rsx! { 
       
        div{ id: "logo",
             img {  src: ICON}
            }
        div {   id:"MenuButtons",
                button { onclick: connect, id: "connect", "Connect to Device"}
                button { onclick: loadCfg, id: "loadCfg", "Load Config file"}
                button { onclick: actions, id: "actions", "Actions"}
                button { onclick: aquariums, id: "aquariums", {t!("Home_Aquariums")}}
            }
    }
}