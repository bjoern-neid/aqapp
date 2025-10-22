//! This module contains the ESPs view component and helper functions needed by the view.

use crate::backend::communication::connection::get_esp_status;
use crate::backend::persistency::device_config::get_device_configs_from_context;
use crate::backend::persistency::esp::{
    delete_esp, get_esps_from_context, get_existing_esps, EspStatus,
};
use crate::backend::persistency::initialization::is_storage_loaded;
use crate::backend::persistency::notifications::get_notification_targets_from_context;
use crate::backend::persistency::routine::get_routines_from_context;
use crate::components::commons::{ConfirmDialog, ConfirmDialogParams};
use crate::components::error_handling::render_load_screen;
use crate::components::input_validation::render_esp_status;
use crate::components::CONNECT_DEVICE_PATH;
use crate::Route;
use dioxus::prelude::*;
use rust_i18n::t;
use std::collections::HashMap;

/// Renders a view showing all persisted [Esp]s.
#[component]
pub fn DevicesView() -> Element {
    if !is_storage_loaded() {
        return render_load_screen();
    }
    return render_view();
}

fn render_view() -> Element {
    let esps_signal = get_esps_from_context();
    let device_configs_signal = get_device_configs_from_context();
    let routines_signal = get_routines_from_context();
    let notification_targets_signal = get_notification_targets_from_context();

    let router = router();
    let existing_devices = get_existing_esps(esps_signal);
    let mut esp_id_to_status: Signal<HashMap<String, EspStatus>> = use_signal(HashMap::new);
    let delete_dialog_params = use_signal(|| ConfirmDialogParams::default());

    rsx! {
        div { class: "view-container",

            div { class: "view-content form-content",

                label { class: "view-heading-label", {t!("Devices_MyDevices")} }

                ConfirmDialog { parameters: delete_dialog_params }
                table { "data-testid": "table-esps",
                    tr {
                        th { {t!("Devices_IpAddress")} }
                        th { {t!("Devices_Name")} }
                        th { {t!("Devices_Status")} }
                        th { {t!("Devices_Actions")} }
                    }
                    for (_key , esp) in existing_devices.clone().into_iter() {
                        tr {
                            td { class: "table-cell-text", "{esp.ip}" }
                            td { class: "table-cell-text", "{esp.name.clone().unwrap_or_default()}" }
                            {
                                render_esp_status(
                                    esp_id_to_status().get(&esp.id).cloned().unwrap_or(EspStatus::Unknown),
                                )
                            }
                            td {
                                div { class: "table-cell-content",
                                    button {
                                        class: "button button-small primary-button",
                                        onclick: {
                                            let id = esp.id.clone();
                                            move |_| {
                                                router
                                                    .push(Route::EditDeviceView {
                                                        id: { id.clone() },
                                                    });
                                            }
                                        },
                                        "data-testid": "button-esp-edit",
                                        {t!("Devices_Edit")}
                                    }
                                    button {
                                        class: "button button-small primary-button",
                                        onclick: {
                                            let id = esp.id.clone();
                                            move |_| {
                                                router
                                                    .push(Route::DeviceWifiSetupView {
                                                        id: id.clone(),
                                                    });
                                            }
                                        },
                                        "data-testid": "button-esp-wifi-setup",
                                        {t!("Devices_WifiSetup")}
                                    }
                                    button {
                                        class: "button button-small primary-button",
                                        onclick: {
                                            let id = esp.id.clone();
                                            move |_| {
                                                router
                                                    .push(Route::RoutinesView {
                                                        esp_id: id.clone(),
                                                    });
                                            }
                                        },
                                        "data-testid": "button-esp-routines",
                                        {t!("Devices_Routines")}
                                    }
                                    button {
                                        class: "button button-small primary-button",
                                        onclick: {
                                            let id = esp.id.clone();
                                            move |_| {
                                                router
                                                    .push(Route::NotificationTargetsView {
                                                        esp_id: id.clone(),
                                                    });
                                            }
                                        },
                                        "data-testid": "button-esp-notification-targets",
                                        {t!("Devices_NotificationTargets")}
                                    }
                                    button {
                                        class: "button button-small button-red",
                                        onclick: move |_| {
                                            let esp_id_signal = use_signal(|| esp.clone().id);
                                            let delete = move |_| {
                                                delete_esp(
                                                    &esp_id_signal(),
                                                    esps_signal,
                                                    device_configs_signal,
                                                    routines_signal,
                                                    notification_targets_signal,
                                                );
                                            };
                                            let mut current_params = delete_dialog_params();
                                            current_params
                                                .text
                                                .set(t!("Devices_DeletePrompt", ip = esp.ip.to_string()).to_string());
                                            current_params.on_confirm.set(EventHandler::new(delete));
                                            current_params.show.set(true);
                                        },
                                        "data-testid": "button-esp-delete",
                                        {t!("Devices_Delete")}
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
                            .push(Route::EditDeviceView {
                                id: CONNECT_DEVICE_PATH.to_string(),
                            });
                    },
                    "data-testid": "button-esp-add",
                    {t!("Devices_ConnectToNewDevice")}
                }

                button {
                    class: "button primary-button",
                    onclick: move |_| {
                        let mut id_to_status: HashMap<String, EspStatus> = HashMap::new();
                        existing_devices
                            .values()
                            .for_each(|esp| {
                                id_to_status.insert(esp.id.clone(), EspStatus::Checking);
                            });
                        esp_id_to_status.set(id_to_status.clone());
                        let existing_devices_clone = existing_devices.clone();
                        spawn(async move {
                            for esp in existing_devices_clone.values() {
                                let id = esp.id.clone();
                                let status = get_esp_status(&esp.ip).await;
                                id_to_status.insert(id, status);
                                esp_id_to_status.set(id_to_status.clone());
                            }
                        });
                    },
                    "data-testid": "button-esps-check-availability",
                    {t!("Devices_CheckAvailability")}
                }
            }
        }
    }
}
