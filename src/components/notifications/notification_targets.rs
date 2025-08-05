//! This module contains the notification targets view component and helper functions needed by the view.

use crate::backend::communication::notifications::{
    get_notification_targets_from_esp, upload_notification_targets,
};
use crate::backend::error_handling::UserError;
use crate::backend::persistency::esp::get_esp;
use crate::backend::persistency::initialization::is_storage_loaded;
use crate::backend::persistency::notifications::{
    get_notification_targets, get_notification_targets_from_context, save_notification_targets,
};
use crate::components::error_handling::{
    render_error_view, render_load_screen, render_loading_indicator, render_request_result,
};
use crate::components::{notification_targets, ADD_DEVICE_PATH};
use crate::Route;
use aqlib::schemas::notification::telegram_target::TelegramTarget;
use aqlib::schemas::notification::NotificationTargets;
use dioxus::prelude::*;
use rust_i18n::t;

/// Renders a view allowing to show and edit the [Routine]s  of the given ESP.
/// * `esp_id` The id of the [Esp] of which the [Routine]s shall be shown.
#[component]
pub fn NotificationTargetsView(esp_id: String) -> Element {
    if !is_storage_loaded() {
        return render_load_screen();
    }
    if get_esp(&esp_id).is_none() {
        let error_msg = t!("EditDevice_ErrorDeviceNotFound", id = esp_id).to_string();
        return render_error_view(error_msg);
    }
    return render_view(esp_id);
}

fn render_view(esp_id: String) -> Element {
    let esp_id_signal = use_signal(|| esp_id.clone());
    let mut is_loading = use_signal(|| false);
    let mut notification_targets_signal = get_notification_targets_from_context();

    let mut is_uploading = use_signal(|| false);
    let mut request_result: Signal<Option<Result<String, UserError>>> = use_signal(|| None);

    // TODO: Check if current_notification_targets signal is updated
    let load_notification_targets_from_esp = move |_| {
        is_loading.set(true);
        spawn(async move {
            let notification_targets_result =
                get_notification_targets_from_esp(&esp_id_signal()).await;
            request_result.set(Some(
                notification_targets_result
                    .clone()
                    .map(|_ok| t!("NotificationTargets_LoadFromEspSuccessful").to_string()),
            ));
            if let Ok(notification_targets) = notification_targets_result {
                save_notification_targets(
                    &esp_id_signal(),
                    &notification_targets,
                    &mut notification_targets_signal,
                );
            }
            is_loading.set(false);
        });
    };

    let upload_notification_targets_to_esp = move |_| {
        is_uploading.set(true);
        spawn(async move {
            let notification_targets =
                get_notification_targets(&esp_id_signal(), &notification_targets_signal)
                    .unwrap_or_default();
            let upload_result =
                upload_notification_targets(&esp_id_signal(), &notification_targets).await;
            request_result.set(Some(
                upload_result.map(|_ok| t!("NotificationTargets_UploadSuccessful").to_string()),
            ));
            is_uploading.set(false);
        });
    };

    rsx! {
        div { class: "view-container",

            div { class: "view-content form-content",

                {render_loading_indicator(is_loading(), t!("ErrorHandling_MsgLoading").as_ref())}
                {render_request_result(request_result)}

                button {
                    class: "button primary-button",
                    onclick: load_notification_targets_from_esp,
                    {t!("NotificationTargets_LoadFromEsp")}
                }

                TelegramTargetsTable { esp_id: esp_id.clone() }
                {
                    render_loading_indicator(
                        is_uploading(),
                        t!("NotificationTargets_UploadingToEsp").as_ref(),
                    )
                }
                button {
                    class: "button primary-button",
                    onclick: upload_notification_targets_to_esp,
                    {t!("NotificationTargets_UploadToEsp")}
                }
            }
        }
    }
}

#[component]
fn TelegramTargetsTable(esp_id: String) -> Element {
    let router = router();
    let mut notification_targets_signal = get_notification_targets_from_context();
    let current_notification_targets =
        get_notification_targets(&esp_id, &notification_targets_signal).unwrap_or_default();

    rsx! {
        label { class: "input-label", {t!("NotificationTargets_TelegramTargets")} }

        button {
            class: "button primary-button button-small",
            onclick: {
                let esp_id_clone = esp_id.clone();
                move |_| {
                    router
                        .push(Route::EditTelegramTargetView {
                            esp_id: esp_id_clone.clone(),
                            telegram_target_id: ADD_DEVICE_PATH.to_string(),
                        });
                }
            },
            "data-testid": "button-add-telegram-target",
            {t!("NotificationTargets_AddTelegramTarget")}
        }

        table { "data-testid": "table-telegram-targets",
            tr {
                th { {t!("NotificationTargets_Id")} }
                th { {t!("NotificationTargets_Actions")} }
            }
            for target in current_notification_targets.telegram_targets.into_iter() {
                tr {
                    td { class: "table-cell-text", "{target.id}" }
                    td {
                        div { class: "table-cell-content",
                            button {
                                class: "button button-small primary-button",
                                onclick: {
                                    let esp_id_clone = esp_id.clone();
                                    move |_| {
                                        router
                                            .push(Route::EditTelegramTargetView {
                                                esp_id: esp_id_clone.clone(),
                                                telegram_target_id: target.id.to_string(),
                                            });
                                    }
                                },
                                "data-testid": "button-edit-telegram-target",
                                {t!("NotificationTargets_Edit")}
                            }
                            button {
                                class: "button button-small button-red",
                                onclick: {
                                    let esp_id_clone = esp_id.clone();
                                    move |_| {
                                        let mut notification_targets = get_notification_targets(
                                                &esp_id_clone,
                                                &notification_targets_signal,
                                            )
                                            .unwrap_or_default();
                                        let mut telegram_targets = notification_targets.telegram_targets.clone();
                                        telegram_targets.retain(|x| x.id != target.id);
                                        notification_targets.telegram_targets = telegram_targets;
                                        save_notification_targets(
                                            &esp_id_clone,
                                            &notification_targets,
                                            &mut notification_targets_signal,
                                        );
                                    }
                                },
                                "data-testid": "button-delete-telegram-target",
                                {t!("NotificationTargets_Remove")}
                            }
                        }
                    }
                }
            }
        }
    }
}
