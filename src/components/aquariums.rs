use dioxus::prelude::*;
use dioxus::hooks::*; 
use dioxus_sdk::storage::use_persistent;
use rust_i18n::t;
use crate::bf::persistency::aquarium;
use crate::bf::persistency::aquarium::Aquarium;
use uuid::Uuid;

rust_i18n::i18n!("locales");

#[component]
pub fn AquariumsView() -> Element {

    let aquarium = Aquarium {id: Uuid::new_v4().to_string(), name: "aquarium1".to_string(), volume_liters: 5.0, floor_height_cm: None};

    let mut aquariums_json = use_persistent("aquariums", || "".to_string());
    let on_start_click = move |_| {
        let aquarium_json = serde_json::to_string(&aquarium).unwrap();
        aquariums_json.set(aquarium_json);
    };

    let on_read_click = move |_| {
        let aquarium_json = aquariums_json();
        let aquarium = serde_json::from_str::<Aquarium>(&aquarium_json).unwrap();
        dioxus::logger::tracing::info!("{:?}", aquarium);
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

            button {
                id: "start-button",
                onclick: on_read_click,
                "Read"
            }
        }
    }
}
