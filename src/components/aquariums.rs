use dioxus::prelude::*;
use dioxus::hooks::*; 
use dioxus_sdk::storage::use_persistent;
use rust_i18n::t;
use crate::bf::persistency::aquarium;
use crate::bf::persistency::aquarium::*;
use crate::components::edit_aquarium;
use crate::components::ADD_AQUARIUM_PATH;
use uuid::Uuid;
use crate::Route;

rust_i18n::i18n!("locales");

#[component]
pub fn AquariumsView() -> Element {
    let router = router();
    let existing_aquariums = get_existing_aquariums();

    rsx! {
        div {
            id: "aquariums-view-container", 

            div {
                id: "aquariums-form",

                label {
                    class: "input-label",
                    {t!("Aquariums_MyAquariums")}
                }
    
                ul {
                    for (_key, aquarium) in existing_aquariums.aquariums.clone().into_iter() {
                        li {
                            "{aquarium.name}  "
                            button {
                                class: "button button-small primary-button",
                                onclick: move |_| {
                                    router.push(Route::EditAquariumView {name: {aquarium.name.clone()}});
                                },
                                {t!("Aquariums_Edit")}
                            }
                        }
                    }
                }

                button {
                    class: "button primary-button",
                    onclick: move |_| {
                        router.push(Route::EditAquariumView {name: {ADD_AQUARIUM_PATH.to_string()}});
                    },
                    {t!("Aquariums_AddNewAquarium")}
                }

            }
        }
    }
}
