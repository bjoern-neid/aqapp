//! This module contains the routines view component and helper functions needed by the view.

use crate::Route;
use crate::backend::communication::routines::{get_routines_from_esp, save_routines_on_esp};
use crate::backend::persistency::esp::{get_esp, get_esps_from_context};
use crate::backend::persistency::global_signals::{
    disable_config_compare_for, enable_config_compare_for, get_esps_to_skip_config_compare,
    get_info_banner_parameters,
};
use crate::backend::persistency::initialization::is_storage_loaded;
use crate::backend::persistency::routine::{
    get_routines, get_routines_from_context, get_routines_without_subscribing, save_routines,
};
use crate::components::ADD_DEVICE_PATH;
use crate::components::commons::{ConfirmDialog, ConfirmDialogParams};
use crate::components::config_compare::{
    ConfigurationType, deserialize_config, show_config_compare_info_banner,
};
use crate::components::error_handling::{
    render_error_view, render_errors, render_load_screen, render_loading_indicator,
    render_success_message,
};
use dioxus::prelude::*;
use rust_i18n::t;

const CONFIGURATION_TYPE: ConfigurationType = ConfigurationType::Routines;

/// Renders a view allowing to show and edit the [Routine]s  of the given ESP.
/// * `esp_id` The id of the [Esp] of which the [Routine]s shall be shown.
#[component]
pub fn RoutinesView(esp_id: String) -> Element {
    let esps_signal = get_esps_from_context();
    if !is_storage_loaded() {
        return render_load_screen();
    }
    if get_esp(&esp_id, esps_signal).is_none() {
        let error_msg = t!("EditDevice_ErrorDeviceNotFound", id = esp_id).to_string();
        return render_error_view(error_msg);
    }
    return render_view(esp_id);
}

fn render_view(esp_id: String) -> Element {
    let esps_signal = get_esps_from_context();
    let esp_id_signal = use_signal(|| esp_id.clone());
    let mut is_loading = use_signal(|| false);
    let mut success_message: Signal<Option<String>> = use_signal(|| None);
    let mut errors: Signal<Vec<String>> = use_signal(Vec::new);
    let mut routines_signal = get_routines_from_context();
    let mut is_uploading = use_signal(|| false);

    let load_routines_from_esp = move |_| {
        is_loading.set(true);
        spawn(async move {
            match get_routines_from_esp(&esp_id_signal(), esps_signal).await {
                Ok(routines_on_esp) => {
                    errors.set(Vec::new());
                    success_message
                        .set(Some(t!("Routines_RoutinesSuccessfullyLoaded").to_string()));
                    save_routines(&esp_id_signal(), &routines_on_esp, &mut routines_signal);
                }
                Err(err) => {
                    let error_msg = t!("Routines_LoadFromEspError", error = err).to_string();
                    errors.set(vec![error_msg]);
                    success_message.set(None);
                }
            }
            is_loading.set(false);
        });
    };
    let load_prompt_params = use_signal(ConfirmDialogParams::default);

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
            .skip_routine_config_esps
            .peek()
            .contains(&current_esp.id)
        {
            return;
        }
        let config_in_app = get_routines_without_subscribing(&current_esp.id, &routines_signal);
        let app_config_text = deserialize_config(config_in_app);
        if app_config_text.is_err() {
            return;
        }

        spawn(async move {
            let config_from_esp = get_routines_from_esp(&current_esp.id, esps_signal).await;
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

    let upload_routines_to_esp = move |_| {
        is_uploading.set(true);
        success_message.set(None);
        errors.set(Vec::new());
        spawn(async move {
            let routines = get_routines(&esp_id_signal(), &routines_signal);
            match save_routines_on_esp(&esp_id_signal(), &routines, esps_signal).await {
                Ok(()) => {
                    success_message.set(Some(
                        t!("Routines_RoutinesSuccessfullyUploaded").to_string(),
                    ));

                    // Show warning if initialization of config fails
                    enable_config_compare_for(
                        &esp_id_signal(),
                        CONFIGURATION_TYPE,
                        skip_config_compare,
                    );
                }
                Err(error) => {
                    errors.set(vec![error]);
                    success_message.set(None);
                }
            }
            is_uploading.set(false);
        });
    };

    rsx! {
        div { class: "view-container",

            div { class: "view-content form-content",
                label { class: "view-heading-label", {t!("Routines_EspRoutines")} }

                {render_loading_indicator(is_loading(), t!("ErrorHandling_MsgLoading").as_ref())}
                {render_errors(errors())}
                {render_success_message(success_message())}

                ConfirmDialog { parameters: load_prompt_params }
                button {
                    class: "button primary-button",
                    onclick: move |_| {
                        let mut current_params = load_prompt_params();
                        current_params.text.set(t!("Routines_LoadFromEspPrompt").to_string());
                        current_params.on_confirm.set(EventHandler::new(load_routines_from_esp));
                        current_params.show.set(true);
                    },
                    "data-testid": "button-routines-load-from-esp",
                    {t!("Routines_LoadRoutinesFromEsp")}
                }

                RoutinesTable { esp_id: esp_id.clone() }
                {render_loading_indicator(is_uploading(), t!("Routines_UploadingToEsp").as_ref())}
                button {
                    class: "button primary-button",
                    onclick: move |_| {
                        let mut current_params = load_prompt_params();
                        current_params.text.set(t!("Routines_UploadToEspPrompt").to_string());
                        current_params.on_confirm.set(EventHandler::new(upload_routines_to_esp));
                        current_params.show.set(true);
                    },
                    "data-testid": "button-routines-upload-to-esp",
                    {t!("Routines_UploadToESP")}
                }
            }
        }
    }
}

#[component]
fn RoutinesTable(esp_id: String) -> Element {
    let router = router();
    let mut routines_signal = get_routines_from_context();
    let existing_routines = get_routines(&esp_id, &routines_signal);
    let delete_dialog_params = use_signal(ConfirmDialogParams::default);

    rsx! {
        label { class: "input-label", {t!("Routines_Routines")} }

        button {
            class: "button primary-button button-small",
            onclick: move |_| {
                router
                    .push(Route::EditRoutineView {
                        esp_id: esp_id.clone(),
                        routine_name: ADD_DEVICE_PATH.to_string(),
                    });
            },
            "data-testid": "button-add-routine",
            {t!("Routines_AddRoutine")}
        }

        ConfirmDialog { parameters: delete_dialog_params }
        table { "data-testid": "table-routines",
            tr {
                th { {t!("Routines_Name")} }
                th { {t!("Routines_Actions")} }
            }
            for routine in existing_routines.into_iter() {
                tr {
                    td { class: "table-cell-text", "{routine.name}" }
                    td {
                        div { class: "table-cell-content",
                            button {
                                class: "button button-small primary-button",
                                onclick: {
                                    let esp_id_clone = esp_id.clone();
                                    let routine_name = routine.name.clone();
                                    move |_| {
                                        router
                                            .push(Route::EditRoutineView {
                                                esp_id: esp_id_clone.clone(),
                                                routine_name: routine_name.clone(),
                                            });
                                    }
                                },
                                "data-testid": "button-edit-routine",
                                {t!("Routines_Edit")}
                            }
                            button {
                                class: "button button-small button-red",
                                onclick: {
                                    let esp_id_signal = use_signal(|| esp_id.clone());
                                    let routine_name_signal = use_signal(|| routine.name);
                                    move |_| {
                                        let delete = move |_| {
                                            let mut all_routines = get_routines(&esp_id_signal(), &routines_signal);
                                            all_routines
                                                .retain(|other_routine| other_routine.name != routine_name_signal());
                                            save_routines(&esp_id_signal(), &all_routines, &mut routines_signal);
                                        };
                                        let mut current_params = delete_dialog_params();
                                        current_params
                                            .text
                                            .set(
                                                t!("Routines_DeletePrompt", name = routine_name_signal()).to_string(),
                                            );
                                        current_params.on_confirm.set(EventHandler::new(delete));
                                        current_params.show.set(true);
                                    }
                                },

                                "data-testid": "button-delete-routine",
                                {t!("Routines_Remove")}
                            }
                        }
                    }
                }
            }
        }
    }
}
