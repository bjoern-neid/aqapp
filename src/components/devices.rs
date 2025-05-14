use crate::backend::persistency::esp::{delete_esp, get_existing_esps};
use crate::Route;
use dioxus::logger::tracing;
use dioxus::prelude::*;
use rust_i18n::t;

#[component]
pub fn DevicesView() -> Element {
    let router = router();
    let existing_devices = get_existing_esps().esps;

    rsx! {
        div { class: "view-container",

            div { class: "view-content form-content",

                label { class: "input-label", {t!("Devices_MyDevices")} }

                table {
                    tr {
                        th { {t!("Devices_IpAddress")} }
                        th { {t!("Devices_Actions")} }
                    }
                    for (_key , esp) in existing_devices.into_iter() {
                        tr {
                            td { class: "table-cell-content", "{esp.ip}  " }
                            td {
                                div { class: "table-cell-content",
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
            }
        }
    }
}
