use crate::backend::communication::connection::update_esp_status;
use crate::backend::persistency::esp::{delete_esp, get_existing_esps, save_esp, Esp, EspStatus};
use crate::Route;
use dioxus::logger::tracing;
use dioxus::prelude::*;
use rust_i18n::t;

#[component]
pub fn DevicesView() -> Element {
    let router = router();
    let mut existing_devices = get_existing_esps().esps;
    let mut existing_devices_clone = existing_devices.clone();

    rsx! {
        div { class: "view-container",

            div { class: "view-content form-content",

                label { class: "input-label", {t!("Devices_MyDevices")} }

                table {
                    tr {
                        th { {t!("Devices_IpAddress")} }
                        th { {t!("Devices_Status")} }
                        th { {t!("Devices_Actions")} }
                    }
                    for (_key , esp) in existing_devices.into_iter() {
                        tr {
                            td { class: "table-cell-text", "{esp.ip}" }
                            {render_status(esp.status)}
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
                                        {t!("Devices_Edit")}
                                    }
                                    button {
                                        class: "button button-small button-red",
                                        onclick: move |_| {
                                            delete_esp(&esp.id);
                                        },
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
                        router.push(Route::Connect);
                    },
                    {t!("Devices_ConnectToNewDevice")}
                }

                button {
                    class: "button primary-button",
                    onclick: move |_| {
                        for esp in existing_devices_clone.values() {
                            let id = esp.id.clone();
                            spawn(async move {
                                update_esp_status(&id).await;
                            });
                        }
                    },
                    {t!("Devices_CheckAvailability")}
                }
            }
        }
    }
}

fn render_status(status: EspStatus) -> Element {
    let status_text = status.as_string();
    let color_class = match status {
        EspStatus::Unknown => "background-gray",
        EspStatus::Available => "background-green",
        EspStatus::Unavailable => "background-red",
    };

    rsx! {
        td {
            div { class: "table-cell-content msg msg-small {color_class}", "{status_text}" }
        }
    }
}
