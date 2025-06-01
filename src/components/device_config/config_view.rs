use crate::backend::communication::configuration::get_config_devices;
use crate::backend::persistency::esp::Esp;
use crate::components::error_handling::{render_error, render_loading_indicator};
use crate::components::persistency::EspSelect;
use aqlib::schemas::devices::simple_pump::SimplePump;
use dioxus::prelude::*;
use rust_i18n::t;

/*
TODO:
- Use LocalStorage for persisting edited device configs
- Add button to config view to re-load device config from esp - overwrites local changes
- On successful upload of device config delete local changes, if upload error occurs, keep them
- When opening config view, check if local version for selected esp is available (if it is, display it)
- Use device id to identify pump / demultiplexer in edit view - URL e.g. "/device-config/[esp-id]/simplepump/[pump-id]"
- When adding new device, use "/simplepump/add" and append to device config on clicking confirm on edit page - do not yet deal with validating unique ids
- Use select for pin number instead of input field? Depends if number of pins shall be fixed
*/

#[component]
pub fn DeviceConfigView() -> Element {
    let selected_esp: Signal<Option<Esp>> = use_signal(|| None);
    let mut is_loading = use_signal(|| false);
    let mut simple_pumps: Signal<Vec<SimplePump>> = use_signal(Vec::new);
    let mut error: Signal<Option<String>> = use_signal(|| None);

    use_effect(move || {
        if let Some(esp) = selected_esp() {
            is_loading.set(true);
            spawn(async move {
                match get_config_devices(esp.id).await {
                    Ok(config) => {
                        simple_pumps.set(config.simple_pumps);
                        error.set(None);
                    }
                    Err(err) => {
                        error.set(Some(err));
                        simple_pumps.set(Vec::new());
                    }
                }
                is_loading.set(false);
            });
        }
    });

    rsx! {
        div { class: "view-container",

            div { class: "view-content form-content",

                EspSelect { selected_esp }

                {render_loading_indicator(is_loading(), t!("ErrorHandling_MsgLoading").as_ref())}
                {render_error(error())}

                label { class: "input-label", {t!("DeviceConfig_SimplePumps")} }

                table {
                    tr {
                        th { {t!("DeviceConfig_Id")} }
                        th { {t!("DeviceConfig_PinNumber")} }
                        th { {t!("DeviceConfig_Actions")} }
                    }
                    for pump in simple_pumps().into_iter() {
                        tr {
                            td { class: "table-cell-text", "{pump.id}" }
                            td { class: "table-cell-text",
                                "{pump.pin_num.map(|pin| pin.to_string()).unwrap_or(\"-\".to_string())}"
                            }
                            td {
                                div { class: "table-cell-content",
                                    button { class: "button button-small primary-button",
                                        {t!("DeviceConfig_Edit")}
                                    }
                                    button { class: "button button-small button-red",
                                        {t!("DeviceConfig_Remove")}
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
