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

    let aquariums_json = get_aquariums_signal();

    let existing_aquariums = get_existing_aquariums(&aquariums_json);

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
                    for aquarium in existing_aquariums.aquariums.values() {
                        li {
                            "{aquarium.name}  "
                            Link {
                                id: "edit-aquarium-button",
                                to: Route::EditAquariumView {
                                    id: {aquarium.id.clone()}
                                },
                                {t!("Aquariums_Edit")}
                            }
                        }
                    }
                }

                Link {
                    class: "button primary-button",
                    to: Route::EditAquariumView {
                        id: {ADD_AQUARIUM_PATH.to_string()}
                    },
                    {t!("Aquariums_AddNewAquarium")}
                }

            }
        }
    }
}
