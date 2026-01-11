//! This module contains the aquariums view component and helper functions needed by the view.

use crate::backend::persistency::aquarium::*;
use crate::backend::persistency::initialization::is_storage_loaded;
use crate::components::commons::{ConfirmDialog, ConfirmDialogParams};
use crate::components::error_handling::render_load_screen;
use crate::components::ADD_AQUARIUM_PATH;
use crate::Route;
use dioxus::prelude::*;
use rust_i18n::t;

rust_i18n::i18n!("locales");

/// Renders a view showing all existing [Aquarium] instances.
#[component]
pub fn AquariumsView() -> Element {
    if !is_storage_loaded() {
        return render_load_screen();
    }
    return render_view();
}

fn render_view() -> Element {
    let router = router();
    let existing_aquariums = get_aquariums_sorted();
    let delete_dialog_params = use_signal(|| ConfirmDialogParams::default());

    rsx! {
        div { class: "view-container",

            div { class: "view-content form-content",

                label { class: "view-heading-label", {t!("Aquariums_MyAquariums")} }

                ConfirmDialog { parameters: delete_dialog_params }
                table { "data-testid": "table-aquariums",
                    tr {
                        th { {t!("Aquariums_Name")} }
                        th { {t!("Aquariums_Actions")} }
                    }
                    for (_key , aquarium) in existing_aquariums.into_iter() {
                        tr {
                            td { class: "table-cell-text", "{aquarium.name}  " }
                            td {
                                div { class: "table-cell-content",
                                    button {
                                        class: "button button-small primary-button",
                                        onclick: {
                                            let id = aquarium.id.clone();
                                            move |_| {
                                                router
                                                    .push(Route::EditAquariumView {
                                                        id: { id.clone() },
                                                    });
                                            }
                                        },
                                        "data-testid": "button-aquarium-edit",
                                        {t!("Aquariums_Edit")}
                                    }
                                    button {
                                        class: "button button-small button-red",
                                        onclick: move |_| {
                                            let aquarium_id = aquarium.clone().id;
                                            let delete = move |_| { delete_aquarium(&aquarium_id) };
                                            let mut current_params = delete_dialog_params();
                                            current_params
                                                .text
                                                .set(t!("Aquariums_DeletePrompt", name = aquarium.name).to_string());
                                            current_params.on_confirm.set(EventHandler::new(delete));
                                            current_params.show.set(true);
                                        },
                                        "data-testid": "button-aquarium-delete",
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
                        router
                            .push(Route::EditAquariumView {
                                id: { ADD_AQUARIUM_PATH.to_string() },
                            });
                    },
                    "data-testid": "button-aquarium-add",
                    {t!("Aquariums_AddNewAquarium")}
                }
            }
        }
    }
}
