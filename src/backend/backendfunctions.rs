use aqlib::schemas::devices::demultiplexer::{self, Demultiplexer};
use aqlib::units::MilliliterPerSecond;
use aqlib::*;
use once_cell::sync::Lazy;
use aqlib::schemas::action::Action;
use aqlib::schemas::action::action_type::ActionType;
use aqlib::schemas::wifi::wifi_configuration::WifiConfiguration;
use aqlib::schemas::wifi::wifi_mode::WifiMode;
use aqlib::schemas::wifi::wifi_ap_configuration::WifiApConfiguration;
use aqlib::schemas::wifi::wifi_sta_configuration::{self, WifiStaConfiguration};
use aqlib::schemas::wifi::auth_method::AuthMethod;
// use aqlib::schemas::devices::demultiplexer::Demultiplexer;
use aqlib::schemas::devices::simple_pump::{self, SimplePump};
use aqlib::schemas::devices::demultiplexer_data::DemultiplexerData;
use aqlib::schemas::devices::Devices;
use std::sync::{Arc, Mutex};
use aqlib::schemas::wifi::wifi_access_point::WifiAccessPoint;
use dioxus::logger::tracing; 

pub static AQ_SERVER: Lazy<Arc<Mutex<AQServer>>> = Lazy::new(|| {
    Arc::new(Mutex::new(AQServer::new(
        "192.168.71.1".parse().unwrap(), // hier ein Default-IP
        2, // Default Timeout
    )))
});

pub async fn connect_device(ip: String) -> Result<(), String> {
    dioxus::logger::tracing::info!("connect_device function entered");
    let timeout = 180;

    {
        let mut aq_server = AQ_SERVER.lock().unwrap();
        // IP ändern, falls nötig
        aq_server.ip(ip.parse().unwrap());
        aq_server.timeout(timeout);
    } 
    let aq_server = AQ_SERVER.lock().unwrap();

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
pub async fn scan_wifi() -> Result<Vec<String>, String> {
    dioxus::logger::tracing::info!("scan wifi function entered");

    let aq_server = AQ_SERVER.lock().unwrap();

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

    let aq_server = AQ_SERVER.lock().unwrap();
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

pub async fn load_config(config_input: String) -> () {
    dioxus::logger::tracing::info!("load_config function entered");
    dioxus::logger::tracing::info!("{config_input}");
    match serde_json::from_str::<aqlib::schemas::devices::Devices>(&config_input) {
        Ok(device_config) => {
            tracing::info!("Ok");
            dioxus::logger::tracing::info!("Device Config Parsed: {:?}",device_config);
            let aq_server = AQ_SERVER.lock().unwrap();

            match aq_server.post_config_devices(&device_config).await {
                Ok(_) => tracing::info!("Post config dev ok{:?}", device_config),
                Err(e) => eprintln!("Failed dev conf: {}", e),
            }
        },
        Err(e) => {
            eprintln!("Failed to parse WiFi configuration: {}", e);
            dioxus::logger::tracing::info!("load_config ERROR");
        }
    }
} 

pub async fn get_config_devices() -> Result<String, String> {

    
    dioxus::logger::tracing::info!("get_config_devices function entered");
    
    let aq_server = AQ_SERVER.lock().unwrap();
    
    match aq_server.get_config_devices().await {
        Ok(device_config) =>  {
            let ids_as_strings: Vec<String> = device_config.simple_pumps.iter()
            .map(|pump| pump.id.to_string())  // Umwandlung von u16 zu String
            .collect();
        let result_string = ids_as_strings.join("\n");
            dioxus::logger::tracing::info!("Get device Config successful, Simple Pump ID's: {:?}", result_string);
            Ok(result_string)
        }
        Err(e) => {
            tracing::info!("Get device Config failed");
            Err(format!("Get device Config failed {:?}", e))
        },
    }
      
} 

pub async fn run_actions(pump_id: u16, ml: u16) -> () {
    let action = Action {
        action_type: ActionType::SimplePumpAmountAction , 
        action_target_id: pump_id,
        simple_pump_amount_action_amount:  Some(ml as f32), 
    };

    dioxus::logger::tracing::info!("run_actions function entered");

    let aq_server = AQ_SERVER.lock().unwrap();
    
    dioxus::logger::tracing::info!("Action: {:?}", action);
    match aq_server.post_action_run(&action).await {
        Ok(_) => tracing::info!("Post action dev ok"),
        Err(e) => tracing::info!("Post action dev failed"),
    }
      
} 