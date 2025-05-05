mod components;
mod backend;
use aqlib::*;
use std::sync::{Arc, Mutex};
use backend::persistency::aquarium::{init_aquariums_context, AquariumsJson};
use dioxus::prelude::*;
use components::*;
use dioxus_sdk::storage::use_persistent;
use crate::backend::persistency::aquarium::Aquariums;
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
        #[route("/edit/:id")]
        EditAquariumView {id: String}
    // #[end_nest] missing here?
}

fn main() {
    let aq_server = Arc::new(Mutex::new(AQServer::new("192.168.178.50".parse().unwrap(), 2)));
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
