use aqlib::*;
use dioxus::logger::tracing; 

pub async fn connect_device(ip: String) -> () {
    dioxus::logger::tracing::info!("connect_device function entered");
    let timeout = 2;
    let aq_server = AQServer::new(ip.parse().unwrap());
    dioxus::logger::tracing::info!("Parsed Ip:{}", aq_server.ip);
    match aq_server.get_wifi().await {
       Ok(wifi_config) => {
           println!("WiFi Configuration: {:?}", wifi_config);
           dioxus::logger::tracing::info!("Connection successful");
       }
       Err(e) => {
           eprintln!("Failed to get WiFi config.");
           dioxus::logger::tracing::info!("Connection failed {e}");
       }
    }
}

pub async fn load_config(config_input: String) -> () {
    dioxus::logger::tracing::info!("load_config function entered");
    dioxus::logger::tracing::info!("{config_input}");
    match serde_json::from_str::<aqlib::schemas::devices::Devices>(&config_input) {
        Ok(device_config) => {
            tracing::info!("Ok");
            let timeout = 2;
            let aq_server = AQServer::new("192.168.71.1".parse().unwrap());

            // Sende die WiFi-Konfiguration an den Server
            match aq_server.post_config_devices(&device_config).await {
                Ok(_) => tracing::info!("Post config dev ok"),
                Err(e) => eprintln!("Failed dev conf: {}", e),
            }
        },
        Err(e) => {
            eprintln!("Failed to parse WiFi configuration: {}", e);
            dioxus::logger::tracing::info!("load_config ERROR");
        }
    }
}