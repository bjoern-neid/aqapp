//! This module contains the AQLight nodes view component and helper functions needed by the view.

use super::ADD_DEVICE_PATH;
use crate::backend::persistency::device_config::{
    get_aqlight_master, get_device_config_or_default, get_device_configs_from_context,
    remove_aqlight_node,
};
use crate::backend::persistency::esp::get_esps_from_context;
use crate::backend::persistency::initialization::is_storage_loaded;
use crate::components::commons::{ConfirmDialog, ConfirmDialogParams};
use crate::components::error_handling::{render_error_view, render_load_screen};
use crate::Route;
use aqlib::schemas::devices::aqlight::AQLightMaster;
use dioxus::prelude::*;
use rust_i18n::t;

/// Renders a view showing all [AQLightNode]s of an [AQLightMaster].
/// * `esp_id` The id of the [Esp] the [AQLightMaster] belongs to.
/// * `aqlight_master_id` The id of the [AQLightMaster] to be shown.
#[component]
pub fn AQLightNodes(esp_id: String, aqlight_master_id: String) -> Element {
    let saved_configs = get_device_configs_from_context();
    if !is_storage_loaded() {
        return render_load_screen();
    }
    let devices = get_device_config_or_default(&esp_id, &saved_configs);
    match get_aqlight_master(&aqlight_master_id, &devices) {
        Some(master) => {
            return render_view(esp_id, master);
        }
        None => {
            let error_msg = t!(
                "EditEspDevice_NoDeviceWithIdExistsForEspWithId",
                device_type = t!("EditEspDevice_AQLightMaster"),
                device_id = aqlight_master_id,
                esp_id = esp_id
            )
            .to_string();
            return render_error_view(error_msg);
        }
    }
}

fn render_view(esp_id: String, aqlight_master: AQLightMaster) -> Element {
    let mut device_configs_signal = get_device_configs_from_context();
    let esps_signal = get_esps_from_context();
    let router = router();
    let esp_id_signal = use_signal(|| esp_id.clone());
    let mut master_signal = use_signal(|| aqlight_master.clone());
    let delete_dialog_params = use_signal(|| ConfirmDialogParams::default());

    // Update view after removing node / updating device config
    use_effect(move || {
        let devices = get_device_config_or_default(&esp_id, &device_configs_signal);
        let master = get_aqlight_master(&aqlight_master.id.to_string(), &devices).unwrap();
        master_signal.set(master.clone());
    });

    rsx! {
        div { class: "view-container",

            div { class: "view-content form-content",
                label { class: "view-heading-label", {t!("AQLightMasterNodes_AQLightNodes")} }

                ConfirmDialog { parameters: delete_dialog_params }
                table { "data-testid": "table-aqlight-nodes",
                    tr {
                        th { {t!("AQLightMasterNodes_Name")} }
                        th { {t!("AQLightMasterNodes_Actions")} }
                    }
                    {
                        master_signal()
                            .nodes
                            .into_iter()
                            .map(|node| {
                                let node_name_signal = use_signal(|| node.name.clone());
                                rsx! {
                                    tr {
                                        td { class: "table-cell-text", "{node.name}" }
                                        td {
                                            div { class: "table-cell-content",
                                                button {
                                                    class: "button button-small primary-button",
                                                    r#type: "button",
                                                    onclick: move |_| {
                                                        router
                                                            .push(Route::EditAQLightNodeView {
                                                                esp_id: esp_id_signal(),
                                                                aqlight_master_id: master_signal().id.to_string(),
                                                                node_name: node_name_signal(),
                                                            });
                                                    },
                                                    "data-testid": "button-edit-aqlight-node",
                                                    {t!("AQLightMasterNodes_Edit")}
                                                }
                                                button {
                                                    class: "button button-small primary-button",
                                                    r#type: "button",
                                                    onclick: move |_| {
                                                        router
                                                            .push(Route::AQLightChangeNodeAddressView {
                                                                esp_id: esp_id_signal(),
                                                                aqlight_master_id: master_signal().id.to_string(),
                                                                node_name: node_name_signal(),
                                                            });
                                                    },
                                                    "data-testid": "button-aqlight-node-change-address",
                                                    {t!("AQLightMasterNodes_ChangeAddress")}
                                                }
                                                button {
                                                    class: "button button-small button-red",
                                                    r#type: "button",
                                                    onclick: move |_| {
                                                        let delete = move |_| {
                                                            remove_aqlight_node(
                                                                &esp_id_signal(),
                                                                master_signal(),
                                                                node_name_signal(),
                                                                &mut device_configs_signal,
                                                            );
                                                        };
                                                        let mut current_params = delete_dialog_params();
                                                        current_params
                                                            .text
                                                            .set(
                                                                t!("AQLightMasterNodes_DeleteNodePrompt", name = node.name).to_string(),
                                                            );
                                                        current_params.on_confirm.set(EventHandler::new(delete));
                                                        current_params.show.set(true);
                                                    },
                                                    "data-testid": "button-remove-aqlight-node",
                                                    {t!("AQLightMasterNodes_Remove")}
                                                }
                                            }
                                        }
                                    }
                                }
                            })
                    }
                }

                button {
                    class: "button primary-button",
                    r#type: "button",
                    onclick: move |_| {
                        router
                            .push(Route::EditAQLightNodeView {
                                esp_id: esp_id_signal(),
                                aqlight_master_id: master_signal().id.to_string(),
                                node_name: ADD_DEVICE_PATH.to_string(),
                            });
                    },
                    "data-testid": "button-add-ds18b20-node",
                    {t!("AQLightMasterNodes_AddNode")}
                }

                button {
                    class: "button primary-button",
                    r#type: "button",
                    onclick: move |_| {
                        router
                            .push(Route::DeviceConfigView {
                                esp_id: esp_id_signal(),
                            });
                    },
                    "data-testid": "button-aqlight-nodes-finish",
                    {t!("AQLightMasterNodes_Finish")}
                }
            }
        }
    }
}
