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
    
                table {
                    tr {
                        th {{t!("Aquariums_Name")}}
                        th {{t!("Aquariums_Actions")}}
                    }
                    for (_key, aquarium) in existing_aquariums.aquariums.clone().into_iter() {
                        tr {
                            td{
                                class: "table-cell-content",
                                "{aquarium.name}  "
                            }
                            td{
                                div {
                                    class: "table-cell-content",
                                    button {
                                        class: "button button-small primary-button",
                                        onclick: {
                                            let name = aquarium.name.clone();
                                            move |_| {
                                                router.push(Route::EditAquariumView {name: {name.clone()}});
                                            }
                                        },
                                        {t!("Aquariums_Edit")}
                                    }
                                    button {
                                        class: "button button-small button-red",
                                        onclick: move |_| {
                                            delete_aquarium(&aquarium.name);
                                        },
                                        {t!("Aquariums_Delete")}
                                    }
                                }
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
