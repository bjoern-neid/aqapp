//! This module contains the DS18B20 nodes view component and helper functions needed only by the view.

use super::ADD_DEVICE_PATH;
use crate::backend::communication::actions::run_action;
use crate::backend::communication::configuration::get_config_devices_with_discovered_ds18b20_nodes;
use crate::backend::persistency::device_config::{
    get_device_config, get_device_configs_from_context, get_ds18b20_master, remove_ds18b20_node,
    save_device_config,
};
use crate::backend::persistency::initialization::is_storage_loaded;
use crate::components::error_handling::{
    render_error_view, render_load_screen, render_loading_indicator, render_request_result,
};
use crate::Route;
use aqlib::api_error::APIError;
use aqlib::schemas::action::ds18b20_search_nodes_action::DS18B20SearchNodesAction;
use aqlib::schemas::devices::ds18b20::DS18B20Master;
use aqlib::schemas::devices::Devices;
use dioxus::prelude::*;
use rust_i18n::t;

/// Renders a view showing all [DS18B20Node]s of a [DS18B20Master].
/// * `esp_id` The id of the [Esp] the [DS18B20Master] belongs to.
/// * `temp_sensor_id` The id of the [DS18B20Master] to be shown.
#[component]
pub fn DS18B20NodesView(esp_id: String, temp_sensor_id: String) -> Element {
    if !is_storage_loaded() {
        return render_load_screen();
    }
    let saved_configs = get_device_configs_from_context();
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

fn render_view(esp_id: String, ds18b20_master: DS18B20Master) -> Element {
    let router = router();
    let mut devices_signal = get_device_configs_from_context();
    let esp_id_signal = use_signal(|| esp_id.clone());
    let mut sensor_signal = use_signal(|| ds18b20_master.clone());
    let mut search_nodes_result: Signal<Option<Result<Devices, String>>> = use_signal(|| None);
    let mut is_searching_nodes = use_signal(|| false);

    // Update sensor_signal to trigger reload of component on change of device config
    // WHen commenting this out, no error
    // Where is save_esp called?
    use_effect(move || {
        let devices = get_device_config(&esp_id, &devices_signal).unwrap();
        let ds18b20_master = get_ds18b20_master(&ds18b20_master.id.to_string(), &devices).unwrap();
        sensor_signal.set(ds18b20_master.clone());
    });

    let search_nodes = move |_| {
        search_nodes_result.set(None);
        is_searching_nodes.set(true);
        spawn(async move {
            let mut signal = get_device_configs_from_context();
            let result = get_config_devices_with_discovered_ds18b20_nodes(
                esp_id_signal(),
                ds18b20_master.id,
            )
            .await;
            search_nodes_result.set(Some(result.clone()));
            if let Ok(active_config) = result {
                // Commenting out does not prevent error
                save_device_config(&esp_id_signal(), &active_config, &mut signal);
            }
            is_searching_nodes.set(false);
        });
    };

    rsx! {
        div { class: "view-container",

            div { class: "view-content form-content",

                {
                    render_request_result(
                        search_nodes_result,
                        t!("Ds18b20View_SearchNodesSuccessful").to_string(),
                    )
                }
                {
                    render_loading_indicator(
                        is_searching_nodes(),
                        t!("Ds18b20View_SearchingNodes").as_ref(),
                    )
                }
                label { class: "input-label", {t!("Ds18b20View_Nodes")} }

                table {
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
                                                    {t!("Ds18b20View_Edit")}
                                                }
                                                button {
                                                    class: "button button-small button-red",
                                                    r#type: "button",
                                                    onclick: move |_| {
                                                        remove_ds18b20_node(
                                                            &esp_id_signal(),
                                                            sensor_signal(),
                                                            node_name_signal(),
                                                            &mut devices_signal,
                                                        );
                                                    },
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
                    {t!("Ds18b20View_Finish")}
                }
            }
        }
    }
}
