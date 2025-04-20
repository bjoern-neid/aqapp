use dioxus::prelude::*;
use dioxus::hooks::*; 
use dioxus_sdk::storage::use_persistent;
use rust_i18n::t;
use crate::bf::persistency::aquarium;
use crate::bf::persistency::aquarium::*;
use uuid::Uuid;

rust_i18n::i18n!("locales");

#[component]
pub fn AquariumsView() -> Element {

    let mut my_aquariums = Aquariums {aquariums: Vec::new()};

    let empty_aquariums = Aquariums {aquariums: Vec::new()};
    let empty_aquariums_json = serde_json::to_string(&empty_aquariums).unwrap();
    let mut aquariums_json = use_persistent("aquariums", || empty_aquariums_json);

    let existing_aquariums = serde_json::from_str::<Aquariums>(&aquariums_json()).unwrap();

    let on_add_aquarium_click = move |_| {
        let new_aquarium = Aquarium {id: Uuid::new_v4().to_string(), name: "aquarium1".to_string(), volume_liters: 5.0, floor_height_cm: None};

        let mut aquariums = serde_json::from_str::<Aquariums>(&aquariums_json()).unwrap();
        aquariums.aquariums.push(new_aquarium);
        let new_aquarium_json = serde_json::to_string(&aquariums).unwrap();
        aquariums_json.set(new_aquarium_json);
    };

    rsx! {
        div {
            id: "aquariums-view-container", 

            label {
                class: "input-label",
                {t!("Aquariums_MyAquariums")}
            }

            ul {
                for aquarium in &existing_aquariums.aquariums {
                    li {
                        "{aquarium.name}"
                    }
                }
            }

            button {
                id: "add-aquarium-button",
                onclick: on_add_aquarium_click,
                {t!("Aquariums_AddNewAquarium")}
            }
        }
    }
}
