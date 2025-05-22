use crate::backend::persistency::esp::{self, get_esp, save_esp, Esp, EspStatus};
use aqlib::schemas::wifi::auth_method::AuthMethod;
use aqlib::schemas::wifi::wifi_ap_configuration::WifiApConfiguration;
use aqlib::schemas::wifi::wifi_configuration::WifiConfiguration;
use aqlib::schemas::wifi::wifi_mode::WifiMode;
use aqlib::schemas::wifi::wifi_sta_configuration::WifiStaConfiguration;
use aqlib::*;
use dioxus::logger::tracing;
use once_cell::sync::Lazy;
use rust_i18n::t;
use std::net::Ipv4Addr;
use std::result::Result::Ok;
use std::sync::{Arc, Mutex};

const SCAN_WIFI_TIMEOUT_SECONDS: u64 = 30;

pub static AQ_SERVER: Lazy<Arc<Mutex<AQServer>>> = Lazy::new(|| {
    Arc::new(Mutex::new(AQServer::new(
        "192.168.71.1".parse().unwrap(), // hier ein Default-IP
        2,                               // Default Timeout
    )))
});

// TODO: What to do if ESP with given IP already exists? Possible if you have multiple networks. Maybe show warning but allow?

pub async fn connect_device(ip: String) -> Result<(), String> {
    dioxus::logger::tracing::info!("connect_device function entered");
    let timeout = 180;

    {
        let mut aq_server = AQ_SERVER.lock().unwrap();
        // IP ändern, falls nötig
        let ip_addr = ip.parse::<Ipv4Addr>().map_err(|e| e.to_string())?;
        aq_server.ip(ip_addr);
        aq_server.timeout(timeout);
    }
    let aq_server = AQ_SERVER.lock().unwrap();

    let mut esp = Esp::new();
    esp.ip(aq_server.ip);
    save_esp(&mut esp.build());

    dioxus::logger::tracing::info!("Parsed Ip:{}", aq_server.ip);
    match aq_server.get_wifi().await {
        Ok(wifi_config) => {
            println!("WiFi Configuration: {:?}", wifi_config);
            dioxus::logger::tracing::info!("WiFi Configuration: {:?}", wifi_config);
            dioxus::logger::tracing::info!("Connection successful");
            Ok(())
        }
        Err(e) => {
            eprintln!("Failed to get WiFi config.");
            dioxus::logger::tracing::info!("Connection failed {e}");
            Err(format!("Failed to get WiFi config: {}", e))
        }
    }
}
pub async fn scan_wifi(esp_id: &str) -> Result<Vec<String>, String> {
    dioxus::logger::tracing::info!("scan wifi function entered");

    let esp_option = get_esp(esp_id);
    if esp_option.is_none() {
        let error_msg = t!("EditDevice_ErrorDeviceNotFound", id = esp_id).to_string();
        return Err(error_msg);
    }

    let mut esp = esp_option.unwrap();
    // WiFi scan takes longer than default timeout
    esp.timeout(SCAN_WIFI_TIMEOUT_SECONDS);
    let aq_server = esp.get_instance().lock().unwrap();

    // TODO: Wifi scan requires longer timeout than 2 seconds - change only for this request?
    // TODO: Show loading notice while scan result is being awaited
    // TODO: When adding new device, redirect to wifi setup view

    let mut result = Ok(Vec::new());
    match aq_server.get_wifi_scan().await {
        Ok(wifi_scan_list) => {
            let ssids: Vec<String> = wifi_scan_list
                .iter()
                .filter_map(|ap| ap.ssid.clone()) // Option<String> -> nur Some(...)
                .collect();

            let result_string = ssids.join("\n");
            dioxus::logger::tracing::info!("Scan successful");
            result = Ok(ssids);
        }
        Err(e) => {
            eprintln!("Failed to get WiFi config.");
            dioxus::logger::tracing::info!("Connection failed {e}");
            result = Err(format!("Scan failed: {}", e));
        }
    }
    drop(aq_server);
    esp.reset_timeout();
    result
}

pub async fn connect_wifi(password: String, ssid: String, esp_id: &str) -> Result<(), String> {
    dioxus::logger::tracing::info!("connect_wifi function entered");
    dioxus::logger::tracing::info!("WiFi SSID: {:?}", ssid);

    let esp_option = get_esp(&esp_id);
    if esp_option.is_none() {
        let error_msg = t!("EditDevice_ErrorDeviceNotFound", id = esp_id).to_string();
        return Err(error_msg);
    }

    let mut esp = esp_option.unwrap();
    let aq_server = esp.get_instance().lock().unwrap();

    let ap_config = WifiApConfiguration {
        ssid: Some("second-esp".to_string()),
        ssid_hidden: Some(false),
        channel: None,
        secondary_channel: None,
        auth_method: Some(AuthMethod::WPAWPA2Personal),
        password: Some("stupidpw".to_string()),
        max_connections: Some(10),
    };
    let sta_config = WifiStaConfiguration {
        ssid: Some(ssid.to_string()),
        bssid: None,
        auth_method: None,
        password: Some(password.to_string()),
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

/// Checks if the [Esp] with the given id can be reached in the network and updates its `status` accordingly.
pub async fn update_esp_status(esp_id: &str) {
    let esp_option = get_esp(esp_id);
    if esp_option.is_none() {
        return;
    }
    let mut esp = esp_option.unwrap();
    let new_status = get_esp_status(&esp.ip).await;

    esp.status = new_status;
    save_esp(&mut esp);
}

/// Checks if the [Esp] with the given id can be reached in the network and return the corresponding [EspStatus].
pub async fn get_esp_status(esp_ip: &Ipv4Addr) -> EspStatus {
    let aq_server = AQServer::new(*esp_ip, 2);
    match aq_server.get_wifi().await {
        Ok(_wifi_config) => EspStatus::Available,
        Err(_e) => EspStatus::Unavailable,
    }
}
