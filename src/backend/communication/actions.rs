use aqlib::schemas::action::Action;
use aqlib::schemas::action::action_type::ActionType;
use dioxus::logger::tracing;

use crate::backend::communication::connection::AQ_SERVER; 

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