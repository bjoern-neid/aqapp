mod components;
mod backend;
mod bf;

use bf::persistency::aquarium::AquariumsJson;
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
        #[route("/edit/:id")]
        EditAquariumView {id: String}
    // #[end_nest] missing here?
}

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {

    let empty_aquariums = Aquariums {aquariums: HashMap::new()};
    let empty_aquariums_json = serde_json::to_string(&empty_aquariums).unwrap();
    let aquariums = use_persistent("aquariums", || empty_aquariums_json);
    use_context_provider(|| AquariumsJson{signal: aquariums});

    rsx! {
        document::Stylesheet { href: CSS }
        
        Router::<Route> {}
    }
}
