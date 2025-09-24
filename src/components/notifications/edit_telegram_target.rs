//! This module contains the edit telegram notification target view component and helper functions needed by the view.

use crate::backend::communication::notifications::{
    is_telegram_bot_token_valid, is_telegram_chat_id_valid,
};
use crate::backend::persistency::initialization::is_storage_loaded;
use crate::backend::persistency::notifications::{
    get_notification_targets, get_notification_targets_from_context,
    get_suggested_notification_target_id, is_notification_target_id_unique,
    save_notification_targets, TelegramTargetBuilder,
};
use crate::components::commons::Checkbox;
use crate::components::error_handling::{
    render_error, render_error_view, render_errors, render_load_screen, render_loading_indicator,
};
use crate::components::input_validation::{ValidatedTextInput, ValidatedTextInputParameters};
use crate::components::util::input_validation::{
    ValidatedNumberInput, ValidatedNumberInputParameters,
};
use crate::components::{DeviceBaseAttributesInput, ADD_DEVICE_PATH};
use crate::Route;
use aqlib::schemas::notification::telegram_target::TelegramTarget;
use aqlib::schemas::notification::NotificationTargets;
use dioxus::prelude::*;
use rust_i18n::t;

/// Renders a view containing input fields to edit a [TelegramTarget].
/// * `esp_id` The id of the [Esp] the notification target belongs to.
/// * `telegram_target_id` The id of the telegram target to be edited. To add a new target, [ADD_DEVICE_PATH] shall be passed.
#[component]
pub fn EditTelegramTargetView(esp_id: String, telegram_target_id: String) -> Element {
    if !is_storage_loaded() {
        return render_load_screen();
    }
    let saved_notification_targets = get_notification_targets_from_context();
    match get_notification_targets(&esp_id, &saved_notification_targets) {
        Some(notification_targets) => {
            if telegram_target_id == ADD_DEVICE_PATH {
                return render_view(
                    esp_id,
                    telegram_target_id,
                    TelegramTargetBuilder::new(),
                    notification_targets,
                );
            }
            match get_telegram_target(&telegram_target_id, &notification_targets) {
                Some(telegram_target) => {
                    return render_view(
                        esp_id,
                        telegram_target_id,
                        TelegramTargetBuilder::from(&telegram_target),
                        notification_targets,
                    );
                }
                None => {
                    let error_msg = t!(
                        "EditEspDevice_NoDeviceWithIdExistsForEspWithId",
                        device_type = t!("EditTelegramTarget_TelegramTarget"),
                        device_id = telegram_target_id,
                        esp_id = esp_id
                    )
                    .to_string();
                    return render_error_view(error_msg);
                }
            }
        }
        None => {
            let error_msg = t!(
                "EditTelegramTarget_ErrorNoNotificationTargetsFoundForEsp",
                id = esp_id
            )
            .to_string();
            return render_error_view(error_msg);
        }
    }
}

fn render_view(
    esp_id: String,
    telegram_target_id: String,
    telegram_target_builder: TelegramTargetBuilder,
    notification_targets: NotificationTargets,
) -> Element {
    let target_id_u8 = telegram_target_id.parse::<u8>().ok();
    let router = router();
    let mut saved_notification_targets = get_notification_targets_from_context();
    let esp_id_signal = use_signal(|| esp_id);
    let notification_targets_signal = use_signal(|| notification_targets);
    let mut is_validating = use_signal(|| false);

    let mut target_builder_signal: Signal<TelegramTargetBuilder> =
        use_signal(|| telegram_target_builder.clone());
    let mut custom_errors: Signal<Vec<String>> = use_signal(Vec::new);
    let use_advanced_options =
        use_signal(|| should_enable_advanced_options(&telegram_target_builder));

    let new_id = use_signal(|| telegram_target_builder.id);
    let recommended_id = get_suggested_notification_target_id(&notification_targets_signal());
    let id_input_params =
        ValidatedNumberInputParameters::new(t!("EditTelegramTarget_Id").to_string(), new_id)
            .initial_value(recommended_id)
            .data_testid("input-telegram-target-id")
            .clone();
    let new_bot_token = use_signal(|| telegram_target_builder.bot_token);
    let bot_token_input_params = ValidatedTextInputParameters::new(
        t!("EditTelegramTarget_BotToken").to_string(),
        new_bot_token,
    )
    .data_testid("input-telegram-target-bot-token")
    .clone();
    let new_chat_id = use_signal(|| telegram_target_builder.chat_id);
    let chat_id_input_params =
        ValidatedTextInputParameters::new(t!("EditTelegramTarget_ChatId").to_string(), new_chat_id)
            .data_testid("input-telegram-target-chat-id")
            .clone();
    let new_business_connection_id = use_signal(|| telegram_target_builder.business_connection_id);
    let business_connection_id_input_params = ValidatedTextInputParameters::new(
        t!("EditTelegramTarget_BusinessConnectionId").to_string(),
        new_business_connection_id,
    )
    .required(false)
    .data_testid("input-telegram-target-chat-id")
    .clone();
    let new_message_thread_id = use_signal(|| telegram_target_builder.message_thread_id);
    let message_thread_input_params = ValidatedNumberInputParameters::new(
        t!("EditTelegramTarget_MessageThreadId").to_string(),
        new_message_thread_id,
    )
    .required(false)
    .data_testid("input-telegram-target-message-thread-id")
    .clone();
    let new_disable_notification = use_signal(|| {
        telegram_target_builder
            .disable_notification
            .unwrap_or_default()
    });
    let new_protect_content =
        use_signal(|| telegram_target_builder.protect_content.unwrap_or_default());
    let new_allow_paid_broadcast = use_signal(|| {
        telegram_target_builder
            .allow_paid_broadcast
            .unwrap_or_default()
    });
    let new_message_effect_id = use_signal(|| telegram_target_builder.message_effect_id);
    let message_effect_id_input_params = ValidatedTextInputParameters::new(
        t!("EditTelegramTarget_MessageEffectId").to_string(),
        new_message_effect_id,
    )
    .required(false)
    .data_testid("input-telegram-target-message-effect-id")
    .clone();

    let validate_telegram_api_parameters =
        async move |builder: TelegramTargetBuilder, errors: &mut Vec<String>| {
            if !is_telegram_bot_token_valid(&builder.bot_token.clone().unwrap_or_default()).await {
                errors.push(t!("EditTelegramTarget_BotTokenInvalid").to_string());
                return;
            }
            if !is_telegram_chat_id_valid(
                &builder.bot_token.unwrap_or_default(),
                &builder.chat_id.unwrap_or_default(),
            )
            .await
            {
                errors.push(t!("EditTelegramTarget_ChatIdInvalid").to_string());
            }
        };

    let set_advanced_parameters = move |builder: &mut TelegramTargetBuilder| {
        if !use_advanced_options() {
            return;
        }
        if let Some(id) = new_business_connection_id() {
            builder.business_connection_id(id);
        }
        if let Some(id) = new_message_thread_id() {
            builder.message_thread_id(id);
        }
        if new_disable_notification() {
            builder.disable_notification(true);
        }
        if new_protect_content() {
            builder.protect_content(true);
        }
        if new_allow_paid_broadcast() {
            builder.allow_paid_broadcast(true);
        }
        if let Some(id) = new_message_effect_id() {
            builder.message_effect_id(id);
        }
    };

    let mut validate = async move || {
        is_validating.set(true);
        let mut builder = TelegramTargetBuilder::new();
        let mut errors: Vec<String> = Vec::new();

        builder.id(new_id().unwrap_or_default());
        builder.bot_token(new_bot_token().unwrap_or_default());
        builder.chat_id(new_chat_id().unwrap_or_default());
        set_advanced_parameters(&mut builder);

        let existing_notification_targets =
            get_notification_targets(&esp_id_signal(), &saved_notification_targets);
        if !is_notification_target_id_unique(
            new_id().unwrap_or_default(),
            target_id_u8,
            &existing_notification_targets.unwrap_or_default(),
        ) {
            errors.push(t!("EditTelegramTarget_ErrorIdAlradyUsed").to_string());
        }
        validate_telegram_api_parameters(builder.clone(), &mut errors).await;
        custom_errors.set(errors);

        target_builder_signal.set(builder);
        is_validating.set(false);
    };

    let save = move |_| {
        spawn(async move {
            let mut notification_targets = notification_targets_signal();
            validate().await;
            if !custom_errors().is_empty() {
                return;
            }
            let mut builder = target_builder_signal();

            let telegram_target = builder.build();
            if let Some(original_target_id) = target_id_u8 {
                let old_target_index = notification_targets
                    .telegram_targets
                    .iter()
                    .position(|target| target.id == original_target_id);
                if let Some(idx) = old_target_index {
                    notification_targets.telegram_targets.remove(idx);
                }
            }

            notification_targets.telegram_targets.push(telegram_target);
            save_notification_targets(
                &esp_id_signal(),
                &notification_targets,
                &mut saved_notification_targets,
            );
            router.push(Route::NotificationTargetsView {
                esp_id: esp_id_signal(),
            });
        });
    };

    rsx! {
        div { class: "view-container",

            form { class: "view-content form-content", onsubmit: save,
                label { class: "view-heading-label",
                    {t!("EditTelegramTarget_TelegramTargetConfiguration")}
                }

                {render_errors(custom_errors())}
                {
                    render_loading_indicator(
                        is_validating(),
                        t!("EditTelegramTarget_Validating").as_ref(),
                    )
                }

                ValidatedNumberInput { parameters: id_input_params }
                ValidatedTextInput { parameters: bot_token_input_params }
                ValidatedTextInput { parameters: chat_id_input_params }

                Checkbox {
                    checked: use_advanced_options,
                    label: t!("EditTelegramTarget_UseAdvandedOptions").to_string(),
                }
                if use_advanced_options() {
                    ValidatedTextInput { parameters: business_connection_id_input_params }
                    ValidatedNumberInput { parameters: message_thread_input_params }
                    ValidatedTextInput { parameters: message_effect_id_input_params }
                    Checkbox {
                        checked: new_disable_notification,
                        label: t!("EditTelegramTarget_DisableNotification").to_string(),
                    }
                    Checkbox {
                        checked: new_protect_content,
                        label: t!("EditTelegramTarget_ProtectContent").to_string(),
                    }
                    Checkbox {
                        checked: new_allow_paid_broadcast,
                        label: t!("EditTelegramTarget_AllowPaidBroadcast").to_string(),
                    }
                }


                button {
                    r#type: "submit",
                    class: "button primary-button",
                    "data-testid": "button-telegram-target-save",
                    {t!("EditDevice_Save")}
                }
            }
        }
    }
}

fn get_telegram_target(
    telegram_target_id: &str,
    notification_targets: &NotificationTargets,
) -> Option<TelegramTarget> {
    let target_id_u8 = telegram_target_id.parse::<u8>().ok()?;
    notification_targets
        .telegram_targets
        .iter()
        .find(|target| target.id == target_id_u8)
        .cloned()
}

/// Returns [true] if the given [TelegramTargetBuilder] contains any settings belonging to the advanced options.
fn should_enable_advanced_options(telegram_target_builder: &TelegramTargetBuilder) -> bool {
    telegram_target_builder.business_connection_id.is_some()
        || telegram_target_builder.message_thread_id.is_some()
        || telegram_target_builder.message_effect_id.is_some()
        || telegram_target_builder.disable_notification.is_some()
        || telegram_target_builder.protect_content.is_some()
        || telegram_target_builder.allow_paid_broadcast.is_some()
}
