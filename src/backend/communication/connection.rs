//! This module contains functions used to send requests to the ESP in order to connect to ESPs.

use crate::backend::communication::commons::get_esp_or_error;
use crate::backend::persistency::esp::{get_esp, Esp, EspStatus, DEFAULT_SERVER_TIMEOUT_SECONDS};
use aqlib::api_error::APIError;
use aqlib::schemas::wifi::auth_method::AuthMethod;
use aqlib::schemas::wifi::wifi_ap_configuration::WifiApConfiguration;
use aqlib::schemas::wifi::wifi_configuration::WifiConfiguration;
use aqlib::schemas::wifi::wifi_mode::WifiMode;
use aqlib::schemas::wifi::wifi_sta_configuration::WifiStaConfiguration;
use aqlib::units::Second;
use aqlib::*;
use dioxus::logger::tracing;
use dioxus::signals::Signal;
use rust_i18n::t;
use std::collections::{HashMap, HashSet};
use std::net::{IpAddr, Ipv4Addr};
use std::result::Result::Ok;
use std::time::Duration;
// Use tokio_with_wasm instead of tokio on WASM target
use tokio_with_wasm::alias as tokio;

const SCAN_WIFI_TIMEOUT_SECONDS: Second = 30;
const WIFI_SCAN_POST_GET_WAIT_TIME_SECONDS: u64 = 3;

pub async fn scan_wifi(
    esp_id: &str,
    esps_signal: Signal<HashMap<String, Esp>>,
) -> Result<Vec<String>, String> {
    dioxus::logger::tracing::info!("scan wifi function entered");

    let mut esp = get_esp_or_error(esp_id, esps_signal).map_err(|err| err.to_string())?;
    let mut aq_server = esp.get_instance();

    if let Err(err) = aq_server.post_wifi_scan().await {
        return create_wifi_scan_error(&err);
    }

    // Scan thread must be started on server before GET request is sent. Otherwise GET will timeout.
    tokio::time::sleep(Duration::from_secs(WIFI_SCAN_POST_GET_WAIT_TIME_SECONDS)).await;
    // New server instance needed as wifi scan leads to TCP connection reset for old connection / instance
    // WiFi scan takes longer than default timeout
    aq_server = esp.get_instance_with_custom_timeout(SCAN_WIFI_TIMEOUT_SECONDS);
    match aq_server.get_wifi_scan().await {
        Ok(wifi_scan_list) => {
            dioxus::logger::tracing::info!(
                "{:?}",
                serde_json::to_string_pretty(&wifi_scan_list).unwrap()
            );
            let ssids: Vec<String> = wifi_scan_list
                .iter()
                .filter_map(|ap| ap.ssid.clone()) // Option<String> -> nur Some(...)
                .collect();

            dioxus::logger::tracing::info!("Scan successful");
            Ok(ssids)
        }
        Err(e) => {
            eprintln!("Failed to get WiFi config.");
            dioxus::logger::tracing::info!("Connection failed {e}");
            create_wifi_scan_error(&e)
        }
    }
}

fn create_wifi_scan_error(error: &APIError) -> Result<Vec<String>, String> {
    let error_msg = t!("Connection_ErrorWifiScanFailed", reason = error.to_string()).to_string();
    Err(error_msg)
}

pub async fn connect_wifi(
    password: Option<String>,
    ssid: String,
    ap_ssid: String,
    ap_password: String,
    esp_id: &str,
    esps_signal: Signal<HashMap<String, Esp>>,
) -> Result<(), String> {
    dioxus::logger::tracing::info!("connect_wifi function entered");
    dioxus::logger::tracing::info!("WiFi SSID: {:?}", ssid);

    let esp_option = get_esp(&esp_id, esps_signal);
    if esp_option.is_none() {
        let error_msg = t!("EditDevice_ErrorDeviceNotFound", id = esp_id).to_string();
        return Err(error_msg);
    }

    let mut esp = esp_option.unwrap();
    let aq_server = esp.get_instance();

    let ap_config = WifiApConfiguration {
        ssid: Some(ap_ssid),
        ssid_hidden: Some(false),
        channel: None,
        secondary_channel: None,
        auth_method: Some(AuthMethod::WPAWPA2Personal),
        password: Some(ap_password),
        max_connections: Some(10),
    };
    let sta_config = WifiStaConfiguration {
        ssid: Some(ssid),
        bssid: None,
        auth_method: None,
        password,
        channel: None,
    };
    let wifi_config = WifiConfiguration {
        mode: WifiMode::Mixed,
        ap_config: Some(ap_config),
        sta_config: Some(sta_config),
    };
    //let wifiStaConf = WifiStaConfiguration::default().ssid(ssid);
    dioxus::logger::tracing::info!("WiFi config: {:?}", wifi_config);
    match aq_server.post_wifi(&wifi_config).await {
        Ok(_) => {
            tracing::info!("Wifi Connection is Ok");
            Ok(())
        }
        Err(e) => {
            tracing::info!("Wifi Connection failed");
            Err(format!("Connection failed: {:?}", e))
        }
    }
}

/// Checks if the [Esp] with the given id can be reached in the network and return the corresponding [EspStatus].
pub async fn get_esp_status(esp_ip: &Ipv4Addr) -> EspStatus {
    let aq_server = AQServer::new(*esp_ip, DEFAULT_SERVER_TIMEOUT_SECONDS);
    match aq_server.post_server_hello().await {
        Ok(()) => EspStatus::Available,
        Err(_e) => EspStatus::Unavailable,
    }
}

/// Tries to discover ESPs on the network and returns the set of IP addresses of the found devices.
#[cfg(not(target_family = "wasm"))]
pub async fn search_for_esps() -> Result<HashSet<IpAddr>, APIError> {
    // Spawn task to avoid blocking the UI since AQServer::find_servers itself is not async
    tokio::task::spawn_blocking(AQServer::find_servers)
        .await
        .map_err(|err| APIError::RequestExecuteError {
            source: t!("Main_UnexpectedErrorWithMessage", message = err.to_string()).to_string(),
        })?
}

pub async fn set_server_name(
    esp_id: &str,
    name: &str,
    esps_signal: Signal<HashMap<String, Esp>>,
) -> Result<(), String> {
    let mut esp = get_esp_or_error(esp_id, esps_signal).map_err(|err| err.to_string())?;
    return esp
        .get_instance()
        .post_server_name(name)
        .await
        .map_err(|err| err.to_string());
}

/// Returns the name saved on the ESP with the given IP or [None] if no ESP is reachable with the given IP.
pub async fn get_server_name(ip: String) -> Option<String> {
    let ip_addr = ip.parse::<Ipv4Addr>().ok()?;
    let aq_server = AQServer::new(ip_addr, DEFAULT_SERVER_TIMEOUT_SECONDS);
    aq_server.get_server_name().await.ok()
}
