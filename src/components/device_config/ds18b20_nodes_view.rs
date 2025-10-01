//! This module contains the DS18B20 nodes view component and helper functions needed by the view.

use super::ADD_DEVICE_PATH;
use crate::backend::communication::configuration::{
    get_config_devices, get_config_devices_with_discovered_ds18b20_nodes,
};
use crate::backend::persistency::device_config::{
    get_device_config, get_device_configs_from_context, get_ds18b20_master, remove_ds18b20_node,
    save_device_config,
};
use crate::backend::persistency::esp::{get_esps_from_context, Esp};
use crate::backend::persistency::initialization::is_storage_loaded;
use crate::components::commons::{ConfirmDialog, ConfirmDialogParams};
use crate::components::error_handling::{
    render_error_view, render_load_screen, render_loading_indicator, render_request_result,
};
use crate::Route;
use aqlib::schemas::devices::ds18b20::DS18B20Master;
use aqlib::schemas::devices::Devices;
use dioxus::prelude::*;
use rust_i18n::t;
use std::collections::HashMap;

/// Renders a view showing all [DS18B20Node]s of a [DS18B20Master].
/// * `esp_id` The id of the [Esp] the [DS18B20Master] belongs to.
/// * `temp_sensor_id` The id of the [DS18B20Master] to be shown.
#[component]
pub fn DS18B20NodesView(esp_id: String, temp_sensor_id: String) -> Element {
    let saved_configs = get_device_configs_from_context();
    if !is_storage_loaded() {
        return render_load_screen();
    }
    match get_device_config(&esp_id, &saved_configs) {
        Some(devices) => match get_ds18b20_master(&temp_sensor_id, &devices) {
            Some(sensor) => {
                return render_view(esp_id, sensor);
            }
            None => {
                let error_msg = t!(
                    "EditEspDevice_NoDeviceWithIdExistsForEspWithId",
                    device_type = t!("EditEspDevice_TemperatureSensor"),
                    device_id = temp_sensor_id,
                    esp_id = esp_id
                )
                .to_string();
                return render_error_view(error_msg);
            }
        },
        None => {
            let error_msg =
                t!("EditEspDevice_ErrorNoDeviceConfigForEspFound", id = esp_id).to_string();
            return render_error_view(error_msg);
        }
    }
}

/// Returns the [DS18B20Master] present in the device configuration of the given ESP.
/// An error message is returned if the ESP is not reachable or does not have such a master in its configuration.
async fn get_ds18b20_master_from_esp(
    esp_id: String,
    ds18b20_master_id: u16,
    esps_signal: Signal<HashMap<String, Esp>>,
) -> Result<DS18B20Master, String> {
    let device_config_on_esp = get_config_devices(esp_id, esps_signal)
        .await
        .map_err(|_err| t!("ErrorHandling_EspNotReachable").to_string())?;
    get_ds18b20_master(&ds18b20_master_id.to_string(), &device_config_on_esp)
        .ok_or(t!("Ds18b20View_MasterNotPresentOnEspNodeSearchNotPossible").to_string())
}

fn render_view(esp_id: String, ds18b20_master: DS18B20Master) -> Element {
    let mut device_configs_signal = get_device_configs_from_context();
    let esps_signal = get_esps_from_context();
    let router = router();
    let esp_id_signal = use_signal(|| esp_id.clone());
    let mut sensor_signal = use_signal(|| ds18b20_master.clone());
    let mut search_nodes_result: Signal<Option<Result<String, String>>> = use_signal(|| None);
    let mut is_searching_nodes = use_signal(|| false);
    let mut delete_dialog_params = use_signal(|| ConfirmDialogParams::new());

    use_effect(move || {
        let devices = get_device_config(&esp_id, &device_configs_signal).unwrap();
        let ds18b20_master = get_ds18b20_master(&ds18b20_master.id.to_string(), &devices).unwrap();
        sensor_signal.set(ds18b20_master.clone());
    });

    let search_nodes = move |_| {
        search_nodes_result.set(None);
        is_searching_nodes.set(true);
        spawn(async move {
            if let Err(error_message) =
                get_ds18b20_master_from_esp(esp_id_signal(), sensor_signal().id, esps_signal).await
            {
                search_nodes_result.set(Some(Err(error_message)));
                is_searching_nodes.set(false);
                return;
            }
            let result = get_config_devices_with_discovered_ds18b20_nodes(
                esp_id_signal(),
                ds18b20_master.id,
                esps_signal,
            )
            .await;
            search_nodes_result.set(Some(
                result
                    .clone()
                    .map(|_ok| t!("Ds18b20View_SearchNodesSuccessful").to_string()),
            ));
            if let Ok(active_config) = result {
                save_device_config(&esp_id_signal(), &active_config, &mut device_configs_signal);
            }
            is_searching_nodes.set(false);
        });
    };

    rsx! {
        div { class: "view-container",

            div { class: "view-content form-content",
                label { class: "view-heading-label", {t!("Ds18b20View_Ds18b20Nodes")} }

                {render_request_result(search_nodes_result)}
                {
                    render_loading_indicator(
                        is_searching_nodes(),
                        t!("Ds18b20View_SearchingNodes").as_ref(),
                    )
                }
                label { class: "input-label", {t!("Ds18b20View_Nodes")} }

                ConfirmDialog { parameters: delete_dialog_params }
                table { "data-testid": "table-ds18b20-nodes",
                    tr {
                        th { {t!("Ds18b20View_Name")} }
                        th { {t!("Ds18b20View_Actions")} }
                    }
                    {
                        sensor_signal()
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
                                                            .push(Route::EditDS18B20NodeView {
                                                                esp_id: esp_id_signal(),
                                                                temp_sensor_id: sensor_signal().id.to_string(),
                                                                node_name: node_name_signal(),
                                                            });
                                                    },
                                                    "data-testid": "button-edit-ds18b20-node",
                                                    {t!("Ds18b20View_Edit")}
                                                }
                                                button {
                                                    class: "button button-small button-red",
                                                    r#type: "button",
                                                    onclick: move |_| {
                                                        let delete = move |_| {
                                                            remove_ds18b20_node(
                                                                &esp_id_signal(),
                                                                sensor_signal(),
                                                                node_name_signal(),
                                                                &mut device_configs_signal,
                                                            );
                                                        };
                                                        let mut current_params = delete_dialog_params();
                                                        current_params.text = t!("Ds18B20View_DeleteNodePrompt", name = node.name)
                                                            .to_string();
                                                        current_params.on_confirm = EventHandler::new(delete);
                                                        current_params.show = true;
                                                        delete_dialog_params.set(current_params);
                                                    },
                                                    "data-testid": "button-remove-ds18b20-node",
                                                    {t!("Ds18b20View_Remove")}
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
                            .push(Route::EditDS18B20NodeView {
                                esp_id: esp_id_signal(),
                                temp_sensor_id: sensor_signal().id.to_string(),
                                node_name: ADD_DEVICE_PATH.to_string(),
                            });
                    },
                    "data-testid": "button-add-ds18b20-node",
                    {t!("Ds18b20View_AddNode")}
                }

                if sensor_signal().nodes.is_empty() {
                    button {
                        class: "button primary-button",
                        r#type: "button",
                        onclick: search_nodes,
                        {t!("Ds18b20View_SearchNodes")}
                    }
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
                    "data-testid": "button-ds18b20-nodes-finish",
                    {t!("Ds18b20View_Finish")}
                }
            }
        }
    }
}
