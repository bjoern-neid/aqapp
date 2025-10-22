//! This module contains the change AQLight node address view component and helper functions needed by the view.

use crate::backend::communication::actions::run_actions;
use crate::backend::persistency::device_config::{
    get_aqlight_master, get_aqlight_node, get_device_config_or_default,
    get_device_configs_from_context, replace_aqlight_node, AQLightNodeBuilder,
};
use crate::backend::persistency::error_handling::PersistencyError;
use crate::backend::persistency::esp::get_esps_from_context;
use crate::backend::persistency::global_signals::{
    get_info_banner_parameters, InfoBannerParameters,
};
use crate::backend::persistency::initialization::is_storage_loaded;
use crate::components::error_handling::{
    render_error_view, render_errors, render_load_screen, render_loading_indicator,
};
use crate::components::input_validation::{ValidatedNumberInput, ValidatedNumberInputParameters};
use crate::components::{AQLIGHT_NODE_ADDRESS_MAX, AQLIGHT_NODE_ADDRESS_MIN};
use crate::Route;
use aqlib::schemas::action::aqlight_set_node_address_action::AQLightSetNodeAddressAction;
use aqlib::schemas::devices::aqlight::{AQLightMaster, AQLightNode};
use dioxus::prelude::*;
use rust_i18n::t;

/// Renders a view to change the address of an [AQLightNode].
/// * `esp_id` The id of the [Esp] the node's master belongs to.
/// * `aqlight_master_id` The id of the [AQLightMaster] the node belongs to.
/// * `node_name` The name of the [AQLightNode] to be used.
#[component]
pub fn AQLightChangeNodeAddressView(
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
        Some(master) => match get_aqlight_node(&node_name, &master) {
            Some(node) => {
                return render_view(esp_id, master, AQLightNodeBuilder::from(&node));
            }
            None => {
                let error_msg = t!(
                    "EditAQLightNode_ErrorNodeWithNameDoesNotExist",
                    node_name = node_name
                )
                .to_string();
                return render_error_view(error_msg);
            }
        },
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

fn render_view(
    esp_id: String,
    master: AQLightMaster,
    mut node_builder: AQLightNodeBuilder,
) -> Element {
    let esp_id_signal = use_signal(|| esp_id);
    let original_node_name = use_signal(|| node_builder.name.clone());
    let original_address = node_builder
        .address
        .ok_or(PersistencyError::GenericPersistencyError)?;
    let new_address: Signal<Option<u8>> = use_signal(|| None);
    let new_address_input_params = ValidatedNumberInputParameters::new(
        t!("AQLightNodeChangeAddress_NewAddress").to_string(),
        new_address,
    )
    .min(AQLIGHT_NODE_ADDRESS_MIN)
    .max(AQLIGHT_NODE_ADDRESS_MAX)
    .data_testid("input-aqlight-change-address-new-node-address")
    .clone();

    let router = router();
    let mut custom_errors: Signal<Vec<String>> = use_signal(Vec::new);

    let mut saved_configs = get_device_configs_from_context();
    let esps_signal = get_esps_from_context();
    let mut info_banner_params = get_info_banner_parameters();
    let device_config = get_device_config_or_default(&esp_id_signal(), &saved_configs);

    let mut master_signal = use_signal(|| master);
    let node_builder_signal = use_signal(|| node_builder);
    let mut is_loading = use_signal(|| false);

    let mut validate = move || {
        let mut errors: Vec<String> = Vec::new();
        if original_address == new_address().unwrap_or_default() {
            errors.push(
                t!("AQLightNodeChangeAddress_NewAddressMustBeDifferentFromOldAddress").to_string(),
            );
        }
        custom_errors.set(errors.clone());
        errors.is_empty()
    };

    let change_address = move |_| {
        if !validate() {
            return;
        }

        let action = AQLightSetNodeAddressAction {
            action_target_id: master_signal().id,
            node_address: original_address,
            node_address_new: new_address().unwrap(),
        };
        spawn(async move {
            is_loading.set(true);
            match run_actions(&esp_id_signal(), &action.into(), esps_signal).await {
                Ok(()) => {
                    let mut builder = node_builder_signal();
                    builder.address(new_address().unwrap_or_default());
                    let node = builder.build();
                    replace_aqlight_node(
                        &esp_id_signal(),
                        master_signal(),
                        original_node_name(),
                        node,
                        &mut saved_configs,
                    );
                    info_banner_params.set(InfoBannerParameters::new(
                        t!("AQLightNodeChangeAddress_AddressChangeSuccessful").to_string(),
                    ));
                    is_loading.set(false);
                    router.push(Route::AQLightNodes {
                        esp_id: esp_id_signal(),
                        aqlight_master_id: master_signal().id.to_string(),
                    });
                }
                Err(error) => {
                    custom_errors.set(vec![t!(
                        "AQLightNodeChangeAddress_ErrorChangingAddress",
                        message = error
                    )
                    .to_string()]);
                    is_loading.set(false);
                }
            }
        });
    };

    rsx! {
        div { class: "view-container",

            form { class: "view-content form-content", onsubmit: change_address,
                label { class: "view-heading-label",
                    {t!("AQLightNodeChangeAddress_AQLightNodeChangeAddress")}
                }

                {render_errors(custom_errors())}
                {
                    render_loading_indicator(
                        is_loading(),
                        t!("AQLightNodeChangeAddress_Changing").as_ref(),
                    )
                }
                ValidatedNumberInput { parameters: new_address_input_params }

                button {
                    r#type: "submit",
                    class: "button primary-button",
                    "data-testid": "button-change-aqlight-node-address",
                    {t!("AQLightNodeChangeAddress_ChangeAddress")}
                }
                button {
                    class: "button primary-button",
                    r#type: "button",
                    onclick: move |_| {
                        router
                            .push(Route::AQLightNodes {
                                esp_id: esp_id_signal(),
                                aqlight_master_id: master_signal().id.to_string(),
                            });
                    },
                    "data-testid": "button-aqlight-change-node-address-finish",
                    {t!("AQLightNodeChangeAddress_Finish")}
                }
            }
        }
    }
}
