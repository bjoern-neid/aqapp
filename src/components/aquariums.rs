use dioxus::prelude::*;
use dioxus::hooks::*; 
use dioxus_sdk::storage::use_persistent;
use rust_i18n::t;

#[component]
pub fn AquariumsView() -> Element {

    let mut aquariums_json = use_persistent("aquariums", || "".to_string());
    let on_start_click = move |_| {
        aquariums_json.set(aquariums_json() + "my-aquarium");
    };

    rsx! {
        div {
            id: "aquariums-view-container", 

            label {
                class: "input-label",
                {aquariums_json()}
            }

            button {
                id: "start-button",
                onclick: on_start_click,
                "Start"
            }
        }
    }
}
