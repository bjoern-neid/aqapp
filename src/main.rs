mod components;
mod backend;
mod bf;

use dioxus::prelude::*;
use components::*;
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

    #[route("/aquariums")]
    AquariumsView,
}

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    rsx! {
        document::Stylesheet { href: CSS }
        
        Router::<Route> {}
    }
}
