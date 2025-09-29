//! This module contains the TDS sensor calibration view view component and helper functions needed by the view.

use crate::backend::communication::configuration::{
    get_config_devices, get_config_devices_with_calibrated_tds_sensor,
};
use crate::backend::persistency::device_config::{
    get_device_config, get_device_configs_from_context, get_tds_sensor, save_device_config,
};
use crate::backend::persistency::esp::{get_esps_from_context, Esp};
use crate::backend::persistency::initialization::is_storage_loaded;
use crate::components::error_handling::{
    render_error_view, render_load_screen, render_loading_indicator, render_request_result,
};
use crate::components::input_validation::{ValidatedNumberInput, ValidatedNumberInputParameters};
use crate::Route;
use aqlib::schemas::devices::tds_sensor::TDSSensor;
use aqlib::units::MicroSiemensPerCentimeter;
use dioxus::prelude::*;
use rust_i18n::t;
use std::collections::HashMap;

const TDS_SOLUTION_FACTOR_CONDUCTIVITY: u32 = 1;
const TDS_SOLUTION_FACTOR_PPM: u32 = 2;

/// Renders a view showing which allows the given TDS sensor to be calibrated.
/// * `esp_id` The id of the [Esp] the [TDSSensor] belongs to.
/// * `tds_sensor_id` The id of the [TDSSensor] to be calibrated.
#[component]
pub fn TDSSensorCalibrationView(esp_id: String, tds_sensor_id: String) -> Element {
    let saved_configs = get_device_configs_from_context();
    if !is_storage_loaded() {
        return render_load_screen();
    }
    match get_device_config(&esp_id, &saved_configs) {
        Some(devices) => match get_tds_sensor(&tds_sensor_id, &devices) {
            Some(sensor) => {
                return render_view(esp_id, sensor);
            }
            None => {
                let error_msg = t!(
                    "EditEspDevice_NoDeviceWithIdExistsForEspWithId",
                    device_type = t!("EditEspDevice_TdsSensor"),
                    device_id = tds_sensor_id,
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

/// Returns the [TDSSensor] present in the device configuration of the given ESP.
/// An error message is returned if the ESP is not reachable or does not have such a TDS sensor in its configuration.
async fn get_tds_sensor_from_esp(
    esp_id: String,
    tds_sensor_id: u16,
    esps_signal: Signal<HashMap<String, Esp>>,
) -> Result<TDSSensor, String> {
    let device_config_on_esp = get_config_devices(esp_id, esps_signal)
        .await
        .map_err(|_err| t!("ErrorHandling_EspNotReachable").to_string())?;
    get_tds_sensor(&tds_sensor_id.to_string(), &device_config_on_esp)
        .ok_or(t!("TDSSensorCalibration_SensorNotFoundOnEspCalibrationNotPossible").to_string())
}

fn render_view(esp_id: String, tds_sensor: TDSSensor) -> Element {
    let mut device_configs_signal = get_device_configs_from_context();
    let esps_signal = get_esps_from_context();
    let router = router();
    let esp_id_signal = use_signal(|| esp_id.clone());
    let mut sensor_signal = use_signal(|| tds_sensor.clone());
    let mut calibration_result: Signal<Option<Result<String, String>>> = use_signal(|| None);
    let mut is_calibrating = use_signal(|| false);
    let mut multiplication_factor = use_signal(|| TDS_SOLUTION_FACTOR_CONDUCTIVITY);
    let solution_value: Signal<Option<MicroSiemensPerCentimeter>> = use_signal(|| None);
    let solution_value_params = ValidatedNumberInputParameters::new(
        t!("TDSSensorCalibration_SolutionValue").to_string(),
        solution_value,
    )
    .data_testid("input-tds-sensor-electrical-conductivity")
    .clone();

    let calibrate = move |_| {
        calibration_result.set(None);
        is_calibrating.set(true);
        spawn(async move {
            if let Err(error_message) =
                get_tds_sensor_from_esp(esp_id_signal(), sensor_signal().id, esps_signal).await
            {
                calibration_result.set(Some(Err(error_message)));
                is_calibrating.set(false);
                return;
            }
            let conductivity =
                multiplication_factor() as f32 * solution_value().unwrap_or_default();
            let result = get_config_devices_with_calibrated_tds_sensor(
                esp_id_signal(),
                tds_sensor.id,
                conductivity,
                esps_signal,
            )
            .await;
            calibration_result.set(Some(
                result
                    .clone()
                    .map(|_ok| t!("TDSSensorCalibration_CalibrationSuccessful").to_string()),
            ));
            if let Ok(active_config) = result {
                save_device_config(&esp_id_signal(), &active_config, &mut device_configs_signal);
            }
            is_calibrating.set(false);
        });
    };

    rsx! {
        div { class: "view-container",

            form { class: "view-content form-content", onsubmit: calibrate,
                label { class: "view-heading-label", {t!("TDSSensorCalibration_TDSSensorCalibration")} }

                {render_request_result(calibration_result)}
                {
                    render_loading_indicator(
                        is_calibrating(),
                        t!("TDSSensorCalibration_Calibrating").as_ref(),
                    )
                }

                label { class: "input-label", {t!("TDSSensorCalibration_CalibrationSolutionDefines")} }
                select {
                    "data-testid": "select-tds-calibration-solution-attribute",
                    onchange: move |event| {
                        let selected = event.value();
                        let new_multiplication_factor = selected
                            .parse::<u32>()
                            .unwrap_or(TDS_SOLUTION_FACTOR_CONDUCTIVITY);
                        multiplication_factor.set(new_multiplication_factor);
                    },
                    option { value: TDS_SOLUTION_FACTOR_CONDUCTIVITY,
                        {t!("TDSSensorCalibration_ElectricalConductivity")}
                    }
                    option { value: TDS_SOLUTION_FACTOR_PPM, {t!("TDSSensorCalibration_TdsValue")} }
                }

                ValidatedNumberInput { parameters: solution_value_params }

                div { class: "horizontal-container",
                    button {
                        class: "button primary-button",
                        r#type: "submit",
                        "data-testid": "button-tds-sensor-calibrate",
                        {t!("TDSSensorCalibration_Calibrate")}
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
                        "data-testid": "button-tds-sensor-calibration-finish",
                        {t!("TDSSensorCalibration_Finish")}
                    }
                }
            }
        }
    }
}
