
use crate::Route;
use dioxus::prelude::*;

static ICON: Asset = asset!("/assets/AQ_Logo.png", ImageAssetOptions::new().with_avif());

#[component]
pub fn MenuView() -> Element {
    let router = router();
    let connect = move |evt| { router.push(Route::Connect); };
    let loadCfg = move |evt| { router.push(Route::LoadConfig); };
    let actions = move |evt| { router.push(Route::ActionsView); };

    rsx! { 
       
        div{ id: "logo",
             img {  src: ICON}
            }
        div {   id:"MenuButtons",
                button { onclick: connect, id: "connect", "Connect to Device"}
                button { onclick: loadCfg, id: "loadCfg", "Load Config file"}
                button { onclick: actions, id: "actions", "Actions"}
            }
    }
}