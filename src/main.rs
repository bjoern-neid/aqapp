mod components;
mod backend;
mod bf;

use bf::persistency::aquarium::{init_aquariums_context, AquariumsJson};
use dioxus::prelude::*;
use components::*;
use dioxus_sdk::storage::use_persistent;
use crate::bf::persistency::aquarium::Aquariums;
use std::collections::HashMap;

static CSS: Asset = asset!("/assets/main.css");

#[derive(Routable, PartialEq, Clone)]
enum Route {
    #[layout(NavBar)]
    #[route("/")]
    MenuView, 

    #[route("/connect")]
    Connect,

    #[route("/loadcfg")]
    LoadConfig,

    #[route("/actions")]
    ActionsView,

    #[nest("/aquariums")]
        #[route("/")]
        AquariumsView,
        #[route("/edit/:name")]
        EditAquariumView {name: String}
    // #[end_nest] missing here?
}

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {

    init_aquariums_context();

    rsx! {
        document::Stylesheet { href: CSS }
        
        Router::<Route> {}
    }
}
