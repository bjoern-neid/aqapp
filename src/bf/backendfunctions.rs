use aqlib::*;
use aqlib::schemas::action::Action;
use aqlib::schemas::action::action_type::ActionType;
use aqlib::schemas::wifi::wifi_configuration::WifiConfiguration;
use aqlib::schemas::wifi::wifi_mode::WifiMode;
use aqlib::schemas::wifi::wifi_ap_configuration::WifiApConfiguration;
use aqlib::schemas::wifi::wifi_sta_configuration::WifiStaConfiguration;
use aqlib::schemas::wifi::auth_method::AuthMethod;
use aqlib::schemas::wifi::wifi_access_point::WifiAccessPoint;
use dioxus::logger::tracing; 

pub async fn connect_device(ip: String) -> Result<Vec<String>, String> {
    dioxus::logger::tracing::info!("connect_device function entered");
    let timeout = 180;
    let aq_server = AQServer::new(ip.parse().unwrap(), timeout);
    dioxus::logger::tracing::info!("Parsed Ip:{}", aq_server.ip);
    match aq_server.get_wifi().await {
       Ok(wifi_config) => {
           println!("WiFi Configuration: {:?}", wifi_config);
           dioxus::logger::tracing::info!("WiFi Configuration: {:?}", wifi_config);
           dioxus::logger::tracing::info!("Connection successful");
       }
       Err(e) => {
           eprintln!("Failed to get WiFi config.");
           dioxus::logger::tracing::info!("Connection failed {e}");
       }
    }
       match aq_server.get_wifi_scan().await {
        Ok(wifi_scan_list) => {
            let ssids: Vec<String> = wifi_scan_list
            .iter()
            .filter_map(|ap| ap.ssid.clone()) // Option<String> -> nur Some(...)
            .collect();

            let result_string = ssids.join("\n");
            dioxus::logger::tracing::info!("Scan successful");
            Ok(ssids)
        }
        Err(e) => {
            eprintln!("Failed to get WiFi config.");
            dioxus::logger::tracing::info!("Connection failed {e}");
            Err(format!("Scan failed: {}", e))
        }
        
     }
       
    
}

pub async fn connect_wifi(password: String, ssid: String, ip: String) ->  Result<(), String> {
    dioxus::logger::tracing::info!("connect_wifi function entered");
    dioxus::logger::tracing::info!("WiFi SSID: {:?}", ssid);
    dioxus::logger::tracing::info!("WiFi Password: {:?}", password);

    let timeout = 60;
    let aq_server = AQServer::new(ip.parse().unwrap(), timeout);
    let ap_config = WifiApConfiguration{
        ssid:               Some("second-esp".to_string()),
        ssid_hidden:        Some(false),
        channel:            None,
        secondary_channel:  None,
        auth_method:        Some(AuthMethod::WPAWPA2Personal),
        password:           Some("stupidpw".to_string()),
        max_connections:    Some(10),
    };
    let sta_config = WifiStaConfiguration{
        ssid:           Some(ssid.to_string()),
        bssid:          None,
        auth_method:    None,
        password:       Some(password.to_string()),
        channel:        None,
    };
    let wifi_config = WifiConfiguration {
        mode:       WifiMode::Mixed, 
        ap_config:  Some(ap_config),
        sta_config: Some(sta_config), 
    };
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

pub async fn load_config(config_input: String) -> () {
    dioxus::logger::tracing::info!("load_config function entered");
    dioxus::logger::tracing::info!("{config_input}");
    match serde_json::from_str::<aqlib::schemas::devices::Devices>(&config_input) {
        Ok(device_config) => {
            tracing::info!("Ok");
            let timeout = 2;
            let aq_server = AQServer::new("192.168.71.1".parse().unwrap(), timeout);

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

pub async fn run_actions() -> () {
    let action = Action {
        action_type: ActionType::SimplePumpAmountAction , 
        action_target_id: 1,
        simple_pump_amount_action_amount:  Some(1 as f32), 
    };

    dioxus::logger::tracing::info!("run_actions function entered");
    let timeout = 6;
    let aq_server = AQServer::new("192.168.71.1".parse().unwrap(), timeout);
    
    dioxus::logger::tracing::info!("Action: {:?}", action);
    match aq_server.post_action_run(&action).await {
        Ok(_) => tracing::info!("Post action dev ok"),
        Err(e) => tracing::info!("Post action dev failed"),
    }
      
} 