//! This module contains the entry point for the app. Initialization necessary on startup is performed here.

mod backend;
mod components;
use crate::backend::persistency::global_signals::{
    init_info_banner_parameters, init_skip_config_compare,
};
use crate::backend::persistency::initialization::{
    initialize_storage_loaded_signal, set_storage_available,
};
use crate::backend::persistency::notifications::init_notification_targets_context;
use crate::backend::persistency::routine::init_routines_context;
use crate::config_compare::ConfigCompareView;
use backend::persistency::aquarium::init_aquariums_context;
use backend::persistency::device_config::init_device_configs_context;
use backend::persistency::esp::init_esps_context;
use components::error_handling::render_error_view;
use components::*;
use dioxus::prelude::*;
use dioxus_sdk::set_dir;
use rust_i18n::t;

pub static APP_ICON: Asset = asset!("assets/AQ_Logo.png", ImageAssetOptions::new().with_avif());

static CSS: Asset = asset!("/assets/main.css");

#[derive(Routable, PartialEq, Clone)]
#[rustfmt::skip]
enum Route {
    #[layout(NavBar)]
        #[layout(InfoBanner)]
            #[route("/")]
            MenuView,

            #[nest("/devices")]
            #[route("/")]
            DevicesView,
            #[route("/edit/:id")]
            EditDeviceView { id: String },
            #[route("/wifi-setup/:id")]
            DeviceWifiSetupView { id: String },
            #[end_nest]
            #[route("/loadcfg")]
            LoadConfig,

            #[nest("/device-config")]
            #[route("/:esp_id")]
            DeviceConfigView { esp_id: String },
            #[route("/:esp_id/simplepump/:simple_pump_id")]
            EditSimplePumpView {
                esp_id: String,
                simple_pump_id: String,
            },
            #[route("/:esp_id/temp_sensor/:temp_sensor_id")]
            EditTempSensorView {
                esp_id: String,
                temp_sensor_id: String,
            },
            #[route("/:esp_id/temp_sensor/:temp_sensor_id/nodes")]
            DS18B20NodesView {
                esp_id: String,
                temp_sensor_id: String,
            },
            #[route("/:esp_id/temp_sensor/:temp_sensor_id/nodes/:node_name")]
            EditDS18B20NodeView {
                esp_id: String,
                temp_sensor_id: String,
                node_name: String,
            },
            #[route("/:esp_id/simplesensor/:simple_sensor_id")]
            EditSimpleSensorView {
                esp_id: String,
                simple_sensor_id: String,
            },
            #[route("/:esp_id/tdssensor/:tds_sensor_id")]
            EditTdsSensorView {
                esp_id: String,
                tds_sensor_id: String,
            },
            #[route("/:esp_id/tdssensor/:tds_sensor_id/calibration")]
            TDSSensorCalibrationView {
                esp_id: String,
                tds_sensor_id: String,
            },
            #[route("/:esp_id/aqlight/:aqlight_master_id")]
            EditAqlightMasterView {
                esp_id: String,
                aqlight_master_id: String,
            },
            #[route("/:esp_id/aqlight/:aqlight_master_id/nodes")]
            AQLightNodes {
                esp_id: String,
                aqlight_master_id: String,
            },
            #[route("/:esp_id/aqlight/:aqlight_master_id/nodes/:node_name/change-address")]
            AQLightChangeNodeAddressView {
                esp_id: String,
                aqlight_master_id: String,
                node_name: String,
            },
            #[route("/:esp_id/aqlight/:aqlight_master_id/nodes/:node_name")]
            EditAQLightNodeView {
                esp_id: String,
                aqlight_master_id: String,
                node_name: String,
            },
            #[route("/:esp_id/demultiplexer/:demultiplexer_id")]
            EditDemultiplexerView {
                esp_id: String,
                demultiplexer_id: String,
            },
            #[end_nest]
            #[route("/actions")]
            ActionsView,

            #[nest("/routines")]
            #[route("/:esp_id")]
            RoutinesView { esp_id: String },
            #[route("/:esp_id/:routine_name")]
            EditRoutineView {
                esp_id: String,
                routine_name: String,
            },
            #[end_nest]
            #[nest("/notification-targets")]
            #[route("/:esp_id")]
            NotificationTargetsView { esp_id: String },
            #[route("/:esp_id/:telegram_target_id")]
            EditTelegramTargetView {
                esp_id: String,
                telegram_target_id: String,
            },
            #[end_nest]
            #[nest("/aquariums")]
            #[route("/")]
            AquariumsView,
            #[route("/edit/:id")]
            EditAquariumView { id: String },
            #[end_nest]
            #[route("/config_compare/:esp_id/:config_type")]
            ConfigCompareView {esp_id: String, config_type: String},
            // Show error view if route does not exist
            #[route("/:..segments")]
            PageNotFound { segments: Vec<String> },
}

fn main() {
    // Set the directory for persistent storage on non-wasm targets. Must be called before launching the app to avoid calling it multiple times.
    set_dir!();
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    init_persistent_signals();
    init_global_signals();
    // Set storage available in effect to avoid signal write while component is running
    use_effect(move || {
        dioxus::logger::tracing::info!("Inside start");
        set_storage_available();
    });

    rsx! {
        document::Stylesheet { href: CSS }
        document::Link { rel: "icon", r#type: "image/x-icon", href: APP_ICON }

        ErrorBoundary {
            handle_error: |error: ErrorContext| {
                if let Some(err) = error.show() {
                    rsx! {
                        {err}
                    }
                } else if let Some(error_representation) = error
                    .errors()
                    .first()
                    .map(|e| e.to_string())
                {
                    let error_message = t!(
                        "Main_UnexpectedErrorWithMessage", message = error_representation
                    )
                        .to_string();
                    return render_error_view(error_message);
                } else {
                    let error_message = t!("Main_UnexpectedError").to_string();
                    return render_error_view(error_message);
                }
            },
            Router::<Route> {}
        }
    }
}

fn init_persistent_signals() {
    init_aquariums_context();
    init_esps_context();
    init_device_configs_context();
    init_routines_context();
    init_notification_targets_context();
    initialize_storage_loaded_signal();
}

fn init_global_signals() {
    init_info_banner_parameters();
    init_skip_config_compare();
}
