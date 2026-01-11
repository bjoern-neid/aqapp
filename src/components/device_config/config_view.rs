//! This module contains the device configuration view component and helper functions needed by the view.

use crate::Route;
use crate::backend::communication::configuration::{
    get_config_devices_active, upload_device_config,
};
use crate::backend::persistency::device_config::{
    get_device_config_or_default, get_device_config_or_default_without_subscribing,
    get_device_configs_from_context, save_device_config,
};
use crate::backend::persistency::esp::{Esp, get_esp, get_esps_from_context};
use crate::backend::persistency::global_signals::{
    disable_config_compare_for, enable_config_compare_for, get_esps_to_skip_config_compare,
    get_info_banner_parameters,
};
use crate::backend::persistency::initialization::is_storage_loaded;
use crate::components::commons::{ConfirmDialog, ConfirmDialogParams, JsonEditor};
use crate::components::config_compare::{
    ConfigurationType, deserialize_config, show_config_compare_info_banner,
};
use crate::components::error_handling::{
    render_errors, render_load_screen, render_loading_indicator, render_request_result,
};
use crate::components::persistency::EspSelect;
use aqlib::schemas::devices::Devices;
use dioxus::prelude::*;
use rust_i18n::t;

pub const ADD_DEVICE_PATH: &str = "add";
const CONFIGURATION_TYPE: ConfigurationType = ConfigurationType::Devices;

/// Renders a view allowing to show and edit the [Devices] configuration of all persisted [Esp]s.
/// * `esp_id` The id of the [Esp] of which the [Devices] shall be shown.
#[component]
pub fn DeviceConfigView(esp_id: String) -> Element {
    if !is_storage_loaded() {
        return render_load_screen();
    }
    return render_view(esp_id);
}

fn render_view(esp_id: String) -> Element {
    let esps_signal = get_esps_from_context();
    let mut is_loading = use_signal(|| false);
    let mut errors: Signal<Vec<String>> = use_signal(Vec::new);
    let mut current_config: Signal<Option<Devices>> = use_signal(|| None);

    let mut show_json_editor = use_signal(|| false);
    let config_from_json_editor: Signal<Option<Devices>> = use_signal(|| None);

    let esp = get_esp(&esp_id, esps_signal);
    let selected_esp: Signal<Option<Esp>> = use_signal(|| esp);
    let mut saved_configs = get_device_configs_from_context();

    let mut is_uploading = use_signal(|| false);
    let mut upload_config_result: Signal<Option<Result<String, String>>> = use_signal(|| None);

    // Update current config signal on change of selected esp and persisted device configs
    use_effect(move || {
        upload_config_result.set(None);
        errors.set(Vec::new());
        match selected_esp() {
            Some(esp) => {
                let saved_config = get_device_config_or_default(&esp.id, &saved_configs);
                current_config.set(Some(saved_config));
            }
            None => {
                current_config.set(None);
            }
        }
    });

    // Compare config active on ESP with version stored in app
    let skip_config_compare = get_esps_to_skip_config_compare();
    let info_banner_params = get_info_banner_parameters();
    use_effect(move || {
        let current_esp_option = selected_esp();
        if current_esp_option.is_none() {
            return;
        }
        let current_esp = current_esp_option.unwrap();
        if skip_config_compare
            .peek()
            .skip_device_config_esps
            .peek()
            .contains(&current_esp.id)
        {
            return;
        }
        let config_in_app =
            get_device_config_or_default_without_subscribing(&current_esp.id, &saved_configs);
        let app_config_text = deserialize_config(config_in_app);
        if app_config_text.is_err() {
            return;
        }

        spawn(async move {
            let config_from_esp =
                get_config_devices_active(current_esp.id.clone(), esps_signal).await;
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

    let load_config_from_esp = move |_| {
        if selected_esp().is_none() {
            return;
        }

        is_loading.set(true);
        spawn(async move {
            let esp_id = selected_esp().unwrap().id;
            match get_config_devices_active(esp_id.clone(), esps_signal).await {
                Ok(config) => {
                    current_config.set(Some(config.clone()));
                    errors.set(Vec::new());
                    save_device_config(&esp_id, &config, &mut saved_configs);
                }
                Err(err) => {
                    let error_msg = t!("DeviceConfig_LoadFromEspError", error = err).to_string();
                    errors.set(vec![error_msg]);
                }
            }
            is_loading.set(false);
        });
    };
    let load_prompt_params = use_signal(ConfirmDialogParams::default);

    // Update view if JSON editor content is submitted
    use_effect(move || {
        if let (Some(config), Some(current_esp_id)) =
            (config_from_json_editor(), selected_esp.peek().clone())
        {
            save_device_config(&current_esp_id.id, &config, &mut saved_configs);
            show_json_editor.set(false);
        }
    });

    let mut validate_config = move || {
        let mut validation_errors: Vec<String> = Vec::new();
        let config_option = current_config();
        if config_option.is_none() {
            return false;
        }
        let config = config_option.unwrap();
        let demultiplexer_ids: Vec<u16> =
            config.demultiplexers.iter().map(|demux| demux.id).collect();
        for pump in config.simple_pumps.into_iter() {
            if let Some(demux_data) = pump.demultiplexer_data {
                if !demultiplexer_ids.contains(&demux_data.demultiplexer_id) {
                    validation_errors.push(
                        t!(
                            "DeviceConfig_ErrorDemultiplexerAssignedToDeviceWithIdDoesNotExist",
                            device_id = pump.id
                        )
                        .to_string(),
                    )
                }
            }
        }
        errors.set(validation_errors.clone());
        validation_errors.is_empty()
    };

    let upload_config_to_esp = move |_| {
        if !validate_config() {
            return;
        }
        spawn(async move {
            let esp = selected_esp();
            if esp.is_none() {
                return;
            }
            is_uploading.set(true);
            let esp_id = esp.unwrap().id;
            let upload_result =
                upload_device_config(&current_config().unwrap(), &esp_id, esps_signal)
                    .await
                    .map(|_ok| t!("DeviceConfig_UploadSuccessful").to_string())
                    .map_err(|err| t!("DeviceConfig_ErrorUploadingToESP", error = err).to_string());
            upload_config_result.set(Some(upload_result.clone()));
            if let Ok(_msg) = upload_result {
                // Show warning if initialization of config fails
                enable_config_compare_for(&esp_id, CONFIGURATION_TYPE, skip_config_compare);
            }
            is_uploading.set(false);
        });
    };

    rsx! {
        div { class: "view-container",

            div { class: "view-content form-content",
                label { class: "view-heading-label", {t!("DeviceConfig_DeviceConfiguration")} }
                {render_errors(errors())}
                if !show_json_editor() {
                    EspSelect { selected_esp }
                }

                if current_config().is_some() {
                    if show_json_editor() {
                        JsonEditor {
                            initial_value: current_config().unwrap(),
                            valid_value: config_from_json_editor,
                            show_editor: show_json_editor,
                        }
                    } else {
                        ConfirmDialog { parameters: load_prompt_params }
                        button {
                            class: "button primary-button",
                            onclick: move |_| {
                                let mut current_params = load_prompt_params();
                                current_params.text.set(t!("DeviceConfig_LoadFromEspPrompt").to_string());
                                current_params.on_confirm.set(EventHandler::new(load_config_from_esp));
                                current_params.show.set(true);
                            },
                            "data-testid": "button-edit-device-load-config-from-esp",
                            {t!("DeviceConfig_LoadConfigFromEsp")}
                        }
                        {render_loading_indicator(is_loading(), t!("ErrorHandling_MsgLoading").as_ref())}
                        button {
                            class: "button button-small primary-button",
                            r#type: "button",
                            onclick: move |_| {
                                show_json_editor.set(true);
                            },
                            "data-testid": "button-edit-device-config-in-json-editor",
                            {t!("DeviceConfig_EditInJsonEditor")}
                        }

                        SimplePumpsTable { selected_esp, current_config }
                        TemperatureSensorsTable { selected_esp, current_config }
                        SimpleSensorsTable { selected_esp, current_config }
                        TdsSensorsTable { selected_esp, current_config }
                        AQLightMastersTable { selected_esp, current_config }
                        DemultiplexersTable { selected_esp, current_config }

                        {
                            render_loading_indicator(
                                is_uploading(),
                                t!("DeviceConfig_UploadingConfig").as_ref(),
                            )
                        }
                        {render_request_result(upload_config_result)}
                        button {
                            class: "button primary-button",
                            onclick: move |_| {
                                let mut current_params = load_prompt_params();
                                current_params.text.set(t!("DeviceConfig_UploadToEspPrompt").to_string());
                                current_params.on_confirm.set(EventHandler::new(upload_config_to_esp));
                                current_params.show.set(true);
                            },
                            "data-testid": "button-edit-device-upload-config-to-esp",
                            {t!("DeviceConfig_UploadToESP")}
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn SimplePumpsTable(
    selected_esp: Signal<Option<Esp>>,
    current_config: Signal<Option<Devices>>,
) -> Element {
    let router = router();
    let mut saved_configs = get_device_configs_from_context();
    let delete_dialog_params = use_signal(|| ConfirmDialogParams::default());

    rsx! {
        label { class: "input-label", {t!("DeviceConfig_SimplePumps")} }

        button {
            class: "button primary-button button-small",
            onclick: move |_| {
                router
                    .push(Route::EditSimplePumpView {
                        esp_id: selected_esp().unwrap().id,
                        simple_pump_id: ADD_DEVICE_PATH.to_string(),
                    });
            },
            "data-testid": "button-add-simple-pump",
            {t!("DeviceConfig_AddDevice")}
        }

        ConfirmDialog { parameters: delete_dialog_params }
        table { "data-testid": "table-simple-pumps",
            tr {
                th { {t!("DeviceConfig_Name")} }
                th { {t!("DeviceConfig_Id")} }
                th { {t!("DeviceConfig_Actions")} }
            }
            for pump in current_config().unwrap().simple_pumps.into_iter() {
                tr {
                    td { class: "table-cell-text", "{pump.name}" }
                    td { class: "table-cell-text", "{pump.id}" }
                    td {
                        div { class: "table-cell-content",
                            button {
                                class: "button button-small primary-button",
                                onclick: move |_| {
                                    router
                                        .push(Route::EditSimplePumpView {
                                            esp_id: selected_esp().unwrap().id,
                                            simple_pump_id: pump.id.to_string(),
                                        });
                                },
                                "data-testid": "button-edit-simple-pump",
                                {t!("DeviceConfig_Edit")}
                            }
                            button {
                                class: "button button-small button-red",
                                onclick: move |_| {
                                    let delete = move |_| {
                                        let config = current_config();
                                        let pumps = current_config().map(|cfg| cfg.simple_pumps);
                                        let pump_index = pumps.iter().flatten().position(|x| x.id == pump.id);
                                        if let (Some(mut config), Some(index)) = (config, pump_index) {
                                            config.simple_pumps.remove(index);
                                            save_device_config(
                                                &selected_esp().unwrap().id,
                                                &config,
                                                &mut saved_configs,
                                            );
                                        }
                                    };
                                    let mut current_params = delete_dialog_params();
                                    current_params
                                        .text
                                        .set(
                                            t!("DeviceConfig_DeleteSimplePumpPrompt", name = pump.name).to_string(),
                                        );
                                    current_params.on_confirm.set(EventHandler::new(delete));
                                    current_params.show.set(true);
                                },
                                "data-testid": "button-remove-simple-pump",
                                {t!("DeviceConfig_Remove")}
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn TemperatureSensorsTable(
    selected_esp: Signal<Option<Esp>>,
    current_config: Signal<Option<Devices>>,
) -> Element {
    let router = router();
    let mut saved_configs = get_device_configs_from_context();
    let delete_dialog_params = use_signal(|| ConfirmDialogParams::default());

    rsx! {
        label { class: "input-label", {t!("DeviceConfig_TemperatureSensors")} }

        button {
            class: "button primary-button button-small",
            onclick: move |_| {
                router
                    .push(Route::EditTempSensorView {
                        esp_id: selected_esp().unwrap().id,
                        temp_sensor_id: ADD_DEVICE_PATH.to_string(),
                    });
            },
            "data-testid": "button-add-temperature-sensor",
            {t!("DeviceConfig_AddDevice")}
        }

        ConfirmDialog { parameters: delete_dialog_params }
        table { "data-testid": "table-temperature-sensors",
            tr {
                th { {t!("DeviceConfig_Name")} }
                th { {t!("DeviceConfig_Id")} }
                th { {t!("DeviceConfig_Actions")} }
            }
            for sensor in current_config().unwrap().ds18b20.into_iter() {
                tr {
                    td { class: "table-cell-text", "{sensor.name}" }
                    td { class: "table-cell-text", "{sensor.id}" }
                    td {
                        div { class: "table-cell-content",
                            button {
                                class: "button button-small primary-button",
                                onclick: move |_| {
                                    router
                                        .push(Route::EditTempSensorView {
                                            esp_id: selected_esp().unwrap().id,
                                            temp_sensor_id: sensor.id.to_string(),
                                        });
                                },
                                "data-testid": "button-edit-temperature-sensor",
                                {t!("DeviceConfig_Edit")}
                            }
                            button {
                                class: "button button-small primary-button",
                                onclick: move |_| {
                                    router
                                        .push(Route::DS18B20NodesView {
                                            esp_id: selected_esp().unwrap().id,
                                            temp_sensor_id: sensor.id.to_string(),
                                        });
                                },
                                "data-testid": "button-temperature-sensor-node-config",
                                {t!("DeviceConfig_Ds18b20Nodes")}
                            }
                            button {
                                class: "button button-small button-red",
                                onclick: move |_| {
                                    let delete = move |_| {
                                        let config = current_config();
                                        let sensors = current_config().map(|cfg| cfg.ds18b20);
                                        let sensor_index = sensors.iter().flatten().position(|x| x.id == sensor.id);
                                        if let (Some(mut config), Some(index)) = (config, sensor_index) {
                                            config.ds18b20.remove(index);
                                            save_device_config(
                                                &selected_esp().unwrap().id,
                                                &config,
                                                &mut saved_configs,
                                            );
                                        }
                                    };
                                    let mut current_params = delete_dialog_params();
                                    current_params
                                        .text
                                        .set(
                                            t!("DeviceConfig_DeleteDS18B20MasterPrompt", name = sensor.name)
                                                .to_string(),
                                        );
                                    current_params.on_confirm.set(EventHandler::new(delete));
                                    current_params.show.set(true);
                                },
                                "data-testid": "button-remove-temperature-sensor",
                                {t!("DeviceConfig_Remove")}
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn SimpleSensorsTable(
    selected_esp: Signal<Option<Esp>>,
    current_config: Signal<Option<Devices>>,
) -> Element {
    let router = router();
    let mut saved_configs = get_device_configs_from_context();
    let delete_dialog_params = use_signal(|| ConfirmDialogParams::default());

    rsx! {
        label { class: "input-label", {t!("DeviceConfig_SimpleSensors")} }

        button {
            class: "button primary-button button-small",
            onclick: move |_| {
                router
                    .push(Route::EditSimpleSensorView {
                        esp_id: selected_esp().unwrap().id,
                        simple_sensor_id: ADD_DEVICE_PATH.to_string(),
                    });
            },
            "data-testid": "button-add-simple-sensor",
            {t!("DeviceConfig_AddDevice")}
        }

        ConfirmDialog { parameters: delete_dialog_params }
        table { "data-testid": "table-simple-sensors",
            tr {
                th { {t!("DeviceConfig_Name")} }
                th { {t!("DeviceConfig_Id")} }
                th { {t!("DeviceConfig_Actions")} }
            }
            for sensor in current_config().unwrap().simple_sensors.into_iter() {
                tr {
                    td { class: "table-cell-text", "{sensor.name}" }
                    td { class: "table-cell-text", "{sensor.id}" }
                    td {
                        div { class: "table-cell-content",
                            button {
                                class: "button button-small primary-button",
                                onclick: move |_| {
                                    router
                                        .push(Route::EditSimpleSensorView {
                                            esp_id: selected_esp().unwrap().id,
                                            simple_sensor_id: sensor.id.to_string(),
                                        });
                                },
                                "data-testid": "button-edit-simple-sensor",
                                {t!("DeviceConfig_Edit")}
                            }
                            button {
                                class: "button button-small button-red",
                                onclick: move |_| {
                                    let delete = move |_| {
                                        let config = current_config();
                                        let sensors = current_config().map(|cfg| cfg.simple_sensors);
                                        let sensor_index = sensors.iter().flatten().position(|x| x.id == sensor.id);
                                        if let (Some(mut config), Some(index)) = (config, sensor_index) {
                                            config.simple_sensors.remove(index);
                                            save_device_config(
                                                &selected_esp().unwrap().id,
                                                &config,
                                                &mut saved_configs,
                                            );
                                        }
                                    };
                                    let mut current_params = delete_dialog_params();
                                    current_params
                                        .text
                                        .set(
                                            t!("DeviceConfig_DeleteSimpleSensorPrompt", name = sensor.name)
                                                .to_string(),
                                        );
                                    current_params.on_confirm.set(EventHandler::new(delete));
                                    current_params.show.set(true);
                                },
                                "data-testid": "button-remove-simple-sensor",
                                {t!("DeviceConfig_Remove")}
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn TdsSensorsTable(
    selected_esp: Signal<Option<Esp>>,
    current_config: Signal<Option<Devices>>,
) -> Element {
    let router = router();
    let mut saved_configs = get_device_configs_from_context();
    let delete_dialog_params = use_signal(|| ConfirmDialogParams::default());

    rsx! {
        label { class: "input-label", {t!("DeviceConfig_TdsSensors")} }

        button {
            class: "button primary-button button-small",
            onclick: move |_| {
                router
                    .push(Route::EditTdsSensorView {
                        esp_id: selected_esp().unwrap().id,
                        tds_sensor_id: ADD_DEVICE_PATH.to_string(),
                    });
            },
            "data-testid": "button-add-tds-sensor",
            {t!("DeviceConfig_AddDevice")}
        }

        ConfirmDialog { parameters: delete_dialog_params }
        table { "data-testid": "table-tds-sensors",
            tr {
                th { {t!("DeviceConfig_Name")} }
                th { {t!("DeviceConfig_Id")} }
                th { {t!("DeviceConfig_Actions")} }
            }
            for sensor in current_config().unwrap().tds_sensors.into_iter() {
                tr {
                    td { class: "table-cell-text", "{sensor.name}" }
                    td { class: "table-cell-text", "{sensor.id}" }
                    td {
                        div { class: "table-cell-content",
                            button {
                                class: "button button-small primary-button",
                                onclick: move |_| {
                                    router
                                        .push(Route::EditTdsSensorView {
                                            esp_id: selected_esp().unwrap().id,
                                            tds_sensor_id: sensor.id.to_string(),
                                        });
                                },
                                "data-testid": "button-edit-tds-sensor",
                                {t!("DeviceConfig_Edit")}
                            }
                            button {
                                class: "button button-small primary-button",
                                onclick: move |_| {
                                    router
                                        .push(Route::TDSSensorCalibrationView {
                                            esp_id: selected_esp().unwrap().id,
                                            tds_sensor_id: sensor.id.to_string(),
                                        });
                                },
                                "data-testid": "button-tds-sensor-calibration",
                                {t!("DeviceConfig_TDSSensorCalibrate")}
                            }
                            button {
                                class: "button button-small button-red",
                                onclick: move |_| {
                                    let delete = move |_| {
                                        let config = current_config();
                                        let sensors = current_config().map(|cfg| cfg.tds_sensors);
                                        let sensor_index = sensors.iter().flatten().position(|x| x.id == sensor.id);
                                        if let (Some(mut config), Some(index)) = (config, sensor_index) {
                                            config.tds_sensors.remove(index);
                                            save_device_config(
                                                &selected_esp().unwrap().id,
                                                &config,
                                                &mut saved_configs,
                                            );
                                        }
                                    };
                                    let mut current_params = delete_dialog_params();
                                    current_params
                                        .text
                                        .set(
                                            t!("DeviceConfig_DeleteTdsSensorPrompt", name = sensor.name).to_string(),
                                        );
                                    current_params.on_confirm.set(EventHandler::new(delete));
                                    current_params.show.set(true);
                                },
                                "data-testid": "button-remove-tds-sensor",
                                {t!("DeviceConfig_Remove")}
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn AQLightMastersTable(
    selected_esp: Signal<Option<Esp>>,
    current_config: Signal<Option<Devices>>,
) -> Element {
    let router = router();
    let mut saved_configs = get_device_configs_from_context();
    let delete_dialog_params = use_signal(|| ConfirmDialogParams::default());

    rsx! {
        label { class: "input-label", {t!("DeviceConfig_AQLightMasters")} }

        button {
            class: "button primary-button button-small",
            onclick: move |_| {
                router
                    .push(Route::EditAqlightMasterView {
                        esp_id: selected_esp().unwrap().id,
                        aqlight_master_id: ADD_DEVICE_PATH.to_string(),
                    });
            },
            "data-testid": "button-add-aqlight-master",
            {t!("DeviceConfig_AddDevice")}
        }

        ConfirmDialog { parameters: delete_dialog_params }
        table { "data-testid": "table-aqlight-masters",
            tr {
                th { {t!("DeviceConfig_Name")} }
                th { {t!("DeviceConfig_Id")} }
                th { {t!("DeviceConfig_Actions")} }
            }
            for aqlight in current_config().unwrap().aqlight.into_iter() {
                tr {
                    td { class: "table-cell-text", "{aqlight.name}" }
                    td { class: "table-cell-text", "{aqlight.id}" }
                    td {
                        div { class: "table-cell-content",
                            button {
                                class: "button button-small primary-button",
                                onclick: move |_| {
                                    router
                                        .push(Route::EditAqlightMasterView {
                                            esp_id: selected_esp().unwrap().id,
                                            aqlight_master_id: aqlight.id.to_string(),
                                        });
                                },
                                "data-testid": "button-edit-aqlight-master",
                                {t!("DeviceConfig_Edit")}
                            }
                            button {
                                class: "button button-small primary-button",
                                onclick: move |_| {
                                    router
                                        .push(Route::AQLightNodes {
                                            esp_id: selected_esp().unwrap().id,
                                            aqlight_master_id: aqlight.id.to_string(),
                                        });
                                },
                                "data-testid": "button-aqlight-master-node-config",
                                {t!("DeviceConfig_AQLightNodes")}
                            }
                            button {
                                class: "button button-small button-red",
                                onclick: move |_| {
                                    let delete = move |_| {
                                        let config = current_config();
                                        let aqlight_masters = current_config().map(|cfg| cfg.aqlight);
                                        let master_index = aqlight_masters
                                            .iter()
                                            .flatten()
                                            .position(|x| x.id == aqlight.id);
                                        if let (Some(mut config), Some(index)) = (config, master_index) {
                                            config.aqlight.remove(index);
                                            save_device_config(
                                                &selected_esp().unwrap().id,
                                                &config,
                                                &mut saved_configs,
                                            );
                                        }
                                    };
                                    let mut current_params = delete_dialog_params();
                                    current_params
                                        .text
                                        .set(
                                            t!("DeviceConfig_DeleteAqlightMasterPrompt", name = aqlight.name)
                                                .to_string(),
                                        );
                                    current_params.on_confirm.set(EventHandler::new(delete));
                                    current_params.show.set(true);
                                },
                                "data-testid": "button-remove-aqlight-master",
                                {t!("DeviceConfig_Remove")}
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn DemultiplexersTable(
    selected_esp: Signal<Option<Esp>>,
    current_config: Signal<Option<Devices>>,
) -> Element {
    let router = router();
    let mut saved_configs = get_device_configs_from_context();
    let delete_dialog_params = use_signal(|| ConfirmDialogParams::default());

    rsx! {
        label { class: "input-label", {t!("DeviceConfig_Demultiplexers")} }

        button {
            class: "button primary-button button-small",
            onclick: move |_| {
                router
                    .push(Route::EditDemultiplexerView {
                        esp_id: selected_esp().unwrap().id,
                        demultiplexer_id: ADD_DEVICE_PATH.to_string(),
                    });
            },
            "data-testid": "button-add-demultiplexer",
            {t!("DeviceConfig_AddDevice")}
        }

        ConfirmDialog { parameters: delete_dialog_params }
        table { "data-testid": "table-demultiplexers",
            tr {
                th { {t!("DeviceConfig_Name")} }
                th { {t!("DeviceConfig_Id")} }
                th { {t!("DeviceConfig_Actions")} }
            }
            for demultiplexer in current_config().unwrap().demultiplexers.into_iter() {
                tr {
                    td { class: "table-cell-text", "{demultiplexer.name}" }
                    td { class: "table-cell-text", "{demultiplexer.id}" }
                    td {
                        div { class: "table-cell-content",
                            button {
                                class: "button button-small primary-button",
                                onclick: move |_| {
                                    router
                                        .push(Route::EditDemultiplexerView {
                                            esp_id: selected_esp().unwrap().id,
                                            demultiplexer_id: demultiplexer.id.to_string(),
                                        });
                                },
                                "data-testid": "button-edit-demultiplexer",
                                {t!("DeviceConfig_Edit")}
                            }
                            button {
                                class: "button button-small button-red",
                                onclick: move |_| {
                                    let delete = move |_| {
                                        let config = current_config();
                                        let demultiplexers = current_config().map(|cfg| cfg.demultiplexers);
                                        let demultiplexer_index = demultiplexers
                                            .iter()
                                            .flatten()
                                            .position(|x| x.id == demultiplexer.id);
                                        if let (Some(mut config), Some(index)) = (config, demultiplexer_index) {
                                            config.demultiplexers.remove(index);
                                            save_device_config(
                                                &selected_esp().unwrap().id,
                                                &config,
                                                &mut saved_configs,
                                            );
                                        }
                                    };
                                    let mut current_params = delete_dialog_params();
                                    current_params
                                        .text
                                        .set(
                                            t!("DeviceConfig_DeleteDemultiplexerPrompt", name = demultiplexer.name)
                                                .to_string(),
                                        );
                                    current_params.on_confirm.set(EventHandler::new(delete));
                                    current_params.show.set(true);
                                },
                                "data-testid": "button-remove-demultiplexer",
                                {t!("DeviceConfig_Remove")}
                            }
                        }
                    }
                }
            }
        }
    }
}
