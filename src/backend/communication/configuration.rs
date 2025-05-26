use crate::backend::persistency::esp::{get_esp, Esp};
use aqlib::*;
use dioxus::logger::tracing;
use rust_i18n::t;

pub async fn load_config(config_input: String, mut esp: Esp) {
    dioxus::logger::tracing::info!("load_config function entered");
    dioxus::logger::tracing::info!("{config_input}");
    match serde_json::from_str::<aqlib::schemas::devices::Devices>(&config_input) {
        Ok(device_config) => {
            tracing::info!("Ok");
            dioxus::logger::tracing::info!("Device Config Parsed: {:?}", device_config);
            let aq_server: std::sync::MutexGuard<'_, AQServer> = esp.get_instance().lock().unwrap();

            match aq_server.post_config_devices(&device_config).await {
                Ok(_) => tracing::info!("Post config dev ok{:?}", device_config),
                Err(e) => eprintln!("Failed dev conf: {}", e),
            }
        }
        Err(e) => {
            eprintln!("Failed to parse WiFi configuration: {}", e);
            dioxus::logger::tracing::info!("load_config ERROR");
        }
    }
}

pub async fn get_config_devices(esp_id: String) -> Result<String, String> {
    dioxus::logger::tracing::info!("get_config_devices function entered");

    let esp_option = get_esp(&esp_id);
    if esp_option.is_none() {
        return Err(t!("EditDevice_ErrorDeviceNotFound", id = esp_id).to_string());
    }
    let mut esp = esp_option.unwrap();
    let aq_server = esp.get_instance().lock().unwrap();

    match aq_server.get_config_devices().await {
        Ok(device_config) => {
            let ids_as_strings: Vec<String> = device_config
                .simple_pumps
                .iter()
                .map(|pump| pump.id.to_string()) // Umwandlung von u16 zu String
                .collect();
            let result_string = ids_as_strings.join("\n");
            dioxus::logger::tracing::info!(
                "Get device Config successful, Simple Pump ID's: {:?}",
                result_string
            );
            Ok(result_string)
        }
        Err(e) => {
            tracing::info!("Get device Config failed");
            Err(format!("Get device Config failed {:?}", e))
        }
    }
}
