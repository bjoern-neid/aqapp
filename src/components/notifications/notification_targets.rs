//! This module contains the notification targets view component and helper functions needed by the view.

use crate::Route;
use crate::backend::communication::notifications::{
    get_notification_targets_from_esp, upload_notification_targets,
};
use crate::backend::error_handling::UserError;
use crate::backend::persistency::esp::{get_esp, get_esps_from_context};
use crate::backend::persistency::global_signals::{
    disable_config_compare_for, enable_config_compare_for, get_esps_to_skip_config_compare,
    get_info_banner_parameters,
};
use crate::backend::persistency::initialization::is_storage_loaded;
use crate::backend::persistency::notifications::{
    get_notification_targets_from_context, get_notification_targets_or_default,
    get_notification_targets_or_default_without_subscribing, save_notification_targets,
};
use crate::components::ADD_DEVICE_PATH;
use crate::components::commons::{ConfirmDialog, ConfirmDialogParams, JsonEditor};
use crate::components::config_compare::{
    ConfigurationType, deserialize_config, show_config_compare_info_banner,
};
use crate::components::error_handling::{
    render_error_view, render_load_screen, render_loading_indicator, render_request_result,
};
use aqlib::schemas::notification::NotificationTargets;
use dioxus::prelude::*;
use rust_i18n::t;

const CONFIGURATION_TYPE: ConfigurationType = ConfigurationType::NotificationTargets;

/// Renders a view allowing to show and edit the [Routine]s  of the given ESP.
/// * `esp_id` The id of the [Esp] of which the [Routine]s shall be shown.
#[component]
pub fn NotificationTargetsView(esp_id: String) -> Element {
    if !is_storage_loaded() {
        return render_load_screen();
    }
    let esps_signal = get_esps_from_context();
    if get_esp(&esp_id, esps_signal).is_none() {
        let error_msg = t!("EditDevice_ErrorDeviceNotFound", id = esp_id).to_string();
        return render_error_view(error_msg);
    }
    return render_view(esp_id);
}

fn render_view(esp_id: String) -> Element {
    let esp_id_signal = use_signal(|| esp_id.clone());
    let mut is_loading = use_signal(|| false);
    let mut notification_targets_signal = get_notification_targets_from_context();
    let esps_signal = get_esps_from_context();

    let mut is_uploading = use_signal(|| false);
    let mut request_result: Signal<Option<Result<String, UserError>>> = use_signal(|| None);

    let mut show_json_editor = use_signal(|| false);
    let config_from_json_editor: Signal<Option<NotificationTargets>> = use_signal(|| None);

    // Update view if JSON editor content is submitted
    use_effect(move || {
        if let Some(config) = config_from_json_editor() {
            save_notification_targets(&esp_id_signal(), &config, &mut notification_targets_signal);
            show_json_editor.set(false);
        }
    });

    let initial_default_notification_target =
        get_notification_targets_or_default(&esp_id, &notification_targets_signal).default_id;
    let default_notification_target_id = use_signal(|| initial_default_notification_target);
    // Update default notification target on change
    use_effect(move || {
        let new_default_target = default_notification_target_id();
        let mut notification_targets = get_notification_targets_or_default_without_subscribing(
            &esp_id,
            &notification_targets_signal,
        );
        notification_targets.default_id = new_default_target;
        save_notification_targets(
            &esp_id_signal(),
            &notification_targets,
            &mut notification_targets_signal,
        );
    });

    // Compare config active on ESP with version stored in app
    let skip_config_compare = get_esps_to_skip_config_compare();
    let info_banner_params = get_info_banner_parameters();
    use_effect(move || {
        let current_esp_option = get_esp(&esp_id_signal(), esps_signal);
        if current_esp_option.is_none() {
            return;
        }
        let current_esp = current_esp_option.unwrap();
        if skip_config_compare
            .peek()
            .skip_notification_target_config_esps
            .peek()
            .contains(&current_esp.id)
        {
            return;
        }
        let config_in_app = get_notification_targets_or_default_without_subscribing(
            &current_esp.id,
            &notification_targets_signal,
        );
        let app_config_text = deserialize_config(config_in_app);
        if app_config_text.is_err() {
            return;
        }

        spawn(async move {
            let config_from_esp =
                get_notification_targets_from_esp(&current_esp.id, esps_signal).await;
            if config_from_esp.is_err() {
                return;
            }
            let esp_config_text = deserialize_config(config_from_esp.unwrap());
            if esp_config_text.is_err() {
                return;
            }
            if esp_config_text.unwrap() != app_config_text.unwrap() {
                show_config_compare_info_banner(
                    &current_esp,
                    CONFIGURATION_TYPE,
                    info_banner_params,
                );
                // Only show warning once per ESP and app session
                disable_config_compare_for(
                    current_esp.id.clone(),
                    CONFIGURATION_TYPE,
                    skip_config_compare,
                );
            }
        });
    });

    let load_notification_targets_from_esp = move |_| {
        is_loading.set(true);
        spawn(async move {
            let notification_targets_result =
                get_notification_targets_from_esp(&esp_id_signal(), esps_signal).await;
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
    let load_prompt_params = use_signal(|| ConfirmDialogParams::default());

    let upload_notification_targets_to_esp = move |_| {
        is_uploading.set(true);
        spawn(async move {
            let notification_targets =
                get_notification_targets_or_default(&esp_id_signal(), &notification_targets_signal);
            let upload_result =
                upload_notification_targets(&esp_id_signal(), &notification_targets, esps_signal)
                    .await;
            request_result.set(Some(
                upload_result
                    .clone()
                    .map(|_ok| t!("NotificationTargets_UploadSuccessful").to_string()),
            ));
            if let Ok(_msg) = upload_result {
                // Show warning if initialization of config fails
                enable_config_compare_for(
                    &esp_id_signal(),
                    CONFIGURATION_TYPE,
                    skip_config_compare,
                );
            }
            is_uploading.set(false);
        });
    };

    rsx! {
        div { class: "view-container",

            div { class: "view-content form-content",
                label { class: "view-heading-label", {t!("NotificationTargets_EspNotificationTargets")} }
                {render_loading_indicator(is_loading(), t!("ErrorHandling_MsgLoading").as_ref())}
                {render_request_result(request_result)}

                ConfirmDialog { parameters: load_prompt_params }
                button {
                    class: "button primary-button",
                    onclick: move |_| {
                        let mut current_params = load_prompt_params();
                        current_params.text.set(t!("NotificationTargets_LoadFromEspPrompt").to_string());
                        current_params
                            .on_confirm
                            .set(EventHandler::new(load_notification_targets_from_esp));
                        current_params.show.set(true);
                    },
                    "data-testid": "button-notification-targets-load-from-esp",
                    {t!("NotificationTargets_LoadFromEsp")}
                }

                button {
                    class: "button button-small primary-button",
                    r#type: "button",
                    onclick: move |_| {
                        show_json_editor.set(true);
                    },
                    "data-testid": "button-edit-notification-targets-in-json-editor",
                    {t!("NotificationTargets_EditInJsonEditor")}
                }

                if show_json_editor() {
                    JsonEditor {
                        initial_value: get_notification_targets_or_default(&esp_id_signal(), &notification_targets_signal),
                        valid_value: config_from_json_editor,
                        show_editor: show_json_editor,
                    }
                } else {

                    label { class: "input-label", {t!("NotificationTargets_DefaultTarget")} }
                    NotificationTargetSelect {
                        esp_id: esp_id_signal(),
                        selected_notification_target: default_notification_target_id,
                    }

                    TelegramTargetsTable { esp_id: esp_id_signal() }
                    {
                        render_loading_indicator(
                            is_uploading(),
                            t!("NotificationTargets_UploadingToEsp").as_ref(),
                        )
                    }
                    button {
                        class: "button primary-button",
                        onclick: move |_| {
                            let mut current_params = load_prompt_params();
                            current_params.text.set(t!("NotificationTargets_UploadToEspPrompt").to_string());
                            current_params
                                .on_confirm
                                .set(EventHandler::new(upload_notification_targets_to_esp));
                            current_params.show.set(true);
                        },
                        "data-testid": "button-notification-targets-upload-to-esp",
                        {t!("NotificationTargets_UploadToEsp")}
                    }
                }
            }
        }
    }
}

/// Renders a select which allows selecting any of the notification targets present for the given ESP id.
/// * `esp_id` The id of the ESP of which the notification targets shall be listed
/// * `selected_notification_target` Signal containing the initially selected notification target. Is replaced with the newly selected one if a selection occurs
#[component]
fn NotificationTargetSelect(esp_id: String, selected_notification_target: Signal<u8>) -> Element {
    let initially_selected_target = selected_notification_target();
    let notification_targets_signal = get_notification_targets_from_context();
    let notification_targets =
        get_notification_targets_or_default(&esp_id, &notification_targets_signal);
    let identifiers = get_identifiers_of_notification_targets(&notification_targets);
    rsx! {
        select {
            onchange: move |event| {
                let selected_id = event.parsed::<u8>().unwrap_or(initially_selected_target);
                selected_notification_target.set(selected_id);
            },
            "data-testid": "select-notification-target",
            {
                identifiers
                    .iter()
                    .map(|(id, target_type)| {
                        let label = format!("{id} ({target_type})");
                        rsx! {
                            option { value: "{id}", initial_selected: "{initially_selected_target == *id}", "{label}" }
                        }
                    })
            }
        }
    }
}

fn get_identifiers_of_notification_targets(
    notification_targets: &NotificationTargets,
) -> Vec<(u8, String)> {
    let mut identifiers: Vec<(u8, String)> = Vec::new();
    identifiers.push((
        notification_targets.serial_target.id,
        t!("NotificationTargets_SerialTarget").to_string(),
    ));
    notification_targets
        .telegram_targets
        .iter()
        .for_each(|target| {
            identifiers.push((
                target.id,
                t!("NotificationTargets_TelegramTarget").to_string(),
            ))
        });
    identifiers
}

#[component]
fn TelegramTargetsTable(esp_id: String) -> Element {
    let router = router();
    let mut notification_targets_signal = get_notification_targets_from_context();
    let current_notification_targets =
        get_notification_targets_or_default(&esp_id, &notification_targets_signal);
    let delete_dialog_params = use_signal(|| ConfirmDialogParams::default());
    let esp_id_signal = use_signal(|| esp_id.clone());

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

        ConfirmDialog { parameters: delete_dialog_params }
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
                                    move |_| {
                                        let delete = move |_| {
                                            let mut notification_targets = get_notification_targets_or_default(
                                                &esp_id_signal(),
                                                &notification_targets_signal,
                                            );
                                            let mut telegram_targets = notification_targets.telegram_targets.clone();
                                            telegram_targets.retain(|x| x.id != target.id);
                                            notification_targets.telegram_targets = telegram_targets;
                                            save_notification_targets(
                                                &esp_id_signal(),
                                                &notification_targets,
                                                &mut notification_targets_signal,
                                            );
                                        };
                                        let mut current_params = delete_dialog_params();
                                        current_params
                                            .text
                                            .set(
                                                t!("NotificationTargets_TargetDeletePrompt", id = target.id)
                                                    .to_string(),
                                            );
                                        current_params.on_confirm.set(EventHandler::new(delete));
                                        current_params.show.set(true);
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

/// Renders checkboxes which allow selecting any of the notification targets present for the given ESP id.
/// Multi selection is possible.
/// * `esp_id` The id of the ESP of which the notification targets shall be listed
/// * `selected_targets` Signal containing the initially selected notification targets. Is replaced with the newly selected ones if a selection occurs
#[component]
pub fn NotificationTargetsCheckboxSelect(
    esp_id: String,
    selected_targets: Signal<Vec<u8>>,
) -> Element {
    let notification_targets_signal = get_notification_targets_from_context();
    let notification_targets =
        get_notification_targets_or_default(&esp_id, &notification_targets_signal);
    let identifiers = get_identifiers_of_notification_targets(&notification_targets);

    let notification_targets_rendered = identifiers.into_iter().map(|(id, target_type)| {
        let checkbox_id = "checkbox-notification-target-".to_string() + &id.to_string();
        let label = format!("{id} ({target_type})");
        rsx! {
            div {
                input {
                    id: "{checkbox_id}",
                    r#type: "checkbox",
                    checked: "{selected_targets().contains(&id)}",
                    "data-testid": "{checkbox_id}",
                    oninput: move |event| {
                        let checked = event.parsed::<bool>().unwrap_or_default();
                        let mut current_selected_targets = selected_targets();
                        match checked {
                            true => {
                                current_selected_targets.push(id);
                            }
                            false => {
                                current_selected_targets.retain(|elem| *elem != id);
                            }
                        }
                        selected_targets.set(current_selected_targets);
                    },
                }
                label { r#for: "{checkbox_id}", {label} }
            }
        }
    });

    rsx! {
        {notification_targets_rendered}
    }
}
