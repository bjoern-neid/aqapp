//! This module contains the edit AQLight node view component and helper functions needed by the view.

use super::ADD_DEVICE_PATH;
use crate::backend::persistency::device_config::{
    get_aqlight_master, get_aqlight_node, get_device_config_or_default,
    get_device_configs_from_context, remove_aqlight_node, replace_aqlight_master,
    replace_aqlight_node, AQLightNodeBuilder,
};
use crate::backend::persistency::error_handling::PersistencyError;
use crate::backend::persistency::initialization::is_storage_loaded;
use crate::components::error_handling::{render_error_view, render_errors, render_load_screen};
use crate::components::input_validation::{
    ValidatedNumberInput, ValidatedNumberInputParameters, ValidatedTextInput,
    ValidatedTextInputParameters,
};
use crate::Route;
use aqlib::schemas::devices::aqlight::{AQLightMaster, AQLightNode};
use dioxus::prelude::*;
use rust_i18n::t;
use strum::IntoEnumIterator;

pub const AQLIGHT_NODE_ADDRESS_MIN: u8 = 1;
pub const AQLIGHT_NODE_ADDRESS_MAX: u8 = 200;

/// Renders a view containing input fields to edit an [AQLightNode].
/// * `esp_id` The id of the [Esp] the device belongs to.
/// * `master_id` The id of the [AQLightMaster] the node belongs to.
/// * `node_name` The name of the [AQLightNode] to be edited. To add a new node, [ADD_DEVICE_PATH] shall be passed.
#[component]
pub fn EditAQLightNodeView(
    esp_id: String,
    aqlight_master_id: String,
    node_name: String,
) -> Element {
    if !is_storage_loaded() {
        return render_load_screen();
    }
    let saved_configs = get_device_configs_from_context();
    let devices = get_device_config_or_default(&esp_id, &saved_configs);
    match get_aqlight_master(&aqlight_master_id, &devices) {
        Some(master) => {
            if node_name == ADD_DEVICE_PATH {
                return render_view(esp_id, aqlight_master_id, AQLightNodeBuilder::new());
            }
            match get_aqlight_node(&node_name, &master) {
                Some(node) => {
                    return render_view(esp_id, aqlight_master_id, AQLightNodeBuilder::from(&node));
                }
                None => {
                    let error_msg = t!(
                        "EditAQLightNode_ErrorNodeWithNameDoesNotExist",
                        node_name = node_name
                    )
                    .to_string();
                    return render_error_view(error_msg);
                }
            }
        }
        None => {
            let error_msg = t!(
                "EditEspDevice_NoDeviceWithIdExistsForEspWithId",
                device_type = t!("EditEspDevice_AQLightMaster"),
                device_id = aqlight_master_id,
                esp_id = esp_id
            )
            .to_string();
            return render_error_view(error_msg);
        }
    }
}

fn render_view(esp_id: String, master_id: String, node_builder: AQLightNodeBuilder) -> Element {
    let original_node_name = use_signal(|| node_builder.name.clone());
    let original_node_address = use_signal(|| node_builder.address.clone());

    let new_name = use_signal(|| node_builder.name.clone());
    let new_address = use_signal(|| node_builder.address.clone());
    let builder_signal = use_signal(|| node_builder);

    let name_input_params =
        ValidatedTextInputParameters::new(t!("EditAQLightNode_Name").to_string(), new_name)
            .data_testid("input-aqlight-node-name")
            .clone();
    let address_input_params =
        ValidatedNumberInputParameters::new(t!("EditAQLightNode_Address").to_string(), new_address)
            .min(AQLIGHT_NODE_ADDRESS_MIN)
            .max(AQLIGHT_NODE_ADDRESS_MAX)
            .data_testid("input-aqlight-node-address")
            .clone();

    let router = router();
    let mut custom_errors: Signal<Vec<String>> = use_signal(Vec::new);

    let mut saved_configs = get_device_configs_from_context();
    let device_config = get_device_config_or_default(&esp_id, &saved_configs);
    let master = get_aqlight_master(&master_id, &device_config)
        .ok_or(PersistencyError::GenericPersistencyError)?;
    let mut master_signal = use_signal(|| master);

    let mut is_node_address_valid = move || {
        if new_address() == original_node_address() {
            return true;
        }
        let existing_addresses: Vec<u8> = master_signal()
            .nodes
            .into_iter()
            .map(|node| node.address)
            .collect();
        !existing_addresses.contains(&new_address.unwrap())
    };

    let mut validate = move || {
        let mut errors: Vec<String> = Vec::new();
        if original_node_name() != new_name() {
            let existing_node_names: Vec<String> = master_signal()
                .nodes
                .into_iter()
                .map(|node| node.name)
                .collect();
            if existing_node_names.contains(&new_name().unwrap()) {
                errors.push(t!("EditAQLightNode_ErrorNameAlreadyExists").to_string())
            }
        }
        if !is_node_address_valid() {
            errors.push(t!("EditAQLightNode_NodeAddressAlreadyUsed").to_string());
        }
        let existing_nodes = master_signal().nodes;

        custom_errors.set(errors.clone());
        errors.is_empty()
    };

    let save = move |_| {
        if !validate() {
            return;
        }

        let mut builder = builder_signal();
        builder.name(new_name().unwrap_or_default());
        builder.address(new_address().unwrap_or_default());
        let node = builder.build();

        let mut master = master_signal();
        replace_aqlight_node(
            &esp_id,
            master,
            original_node_name(),
            node,
            &mut saved_configs,
        );

        router.push(Route::AQLightNodes {
            esp_id: esp_id.clone(),
            aqlight_master_id: master_id.clone(),
        });
    };

    rsx! {
        div { class: "view-container",

            form { class: "view-content form-content", onsubmit: save,
                label { class: "view-heading-label", {t!("EditAQLightNode_AQLightNodeConfiguration")} }

                {render_errors(custom_errors())}

                ValidatedTextInput { parameters: name_input_params }
                ValidatedNumberInput { parameters: address_input_params }

                button {
                    r#type: "submit",
                    class: "button primary-button",
                    "data-testid": "button-save-aqlight-node",
                    {t!("EditDevice_Save")}
                }
            }
        }
    }
}
