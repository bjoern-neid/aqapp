mod components;
mod backend;
mod bf;
use aqlib::*;
use std::sync::{Arc, Mutex};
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
}

fn main() {
    let aq_server = Arc::new(Mutex::new(AQServer::new("192.168.178.50".parse().unwrap(), 2)));
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    rsx! {
        document::Stylesheet { href: CSS }
        
        Router::<Route> {}
    }
}
