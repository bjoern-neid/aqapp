//! This module contains functions to render reusable UI elements used for error handling.

use dioxus::prelude::*;
use rust_i18n::t;
use std::error::Error;
use std::fmt::Display;

/// Render a view showing the given error message.
pub fn render_error_view(message: String) -> Element {
    rsx! {
        div { class: "view-container",
            div { class: "view-content",
                div { class: "msg error-msg", {message} }
            }
        }
    }
}

/// Render a view showing a load screen.
pub fn render_load_screen() -> Element {
    rsx! {
        div { class: "view-container",
            div { class: "view-content",
                {render_loading_indicator(true, t!("ErrorHandling_MsgLoading").as_ref())}
            }
        }
    }
}

/// Render a loading indicator with the given text if `is_loading` is true.
pub fn render_loading_indicator(is_loading: bool, text: &str) -> Element {
    rsx! {
        if is_loading {
            div { class: "flex-container-row msg info-msg",
                div { class: "loader" }
                div { {text} }
            }
        }
    }
}

/// Render the given info message
pub fn render_info_message(message: &str) -> Element {
    rsx! {
        div { class: "msg info-msg", "data-testid": "message-info", {message} }
    }
}

/// Render the given error message if it is [Some].
pub fn render_error(error: Option<String>) -> Element {
    rsx! {
        if error.is_some() {
            div { class: "msg error-msg", "data-testid": "message-error", {error} }
        }
    }
}

/// Render the given error messages.
pub fn render_errors<I>(errors: I) -> Element
where
    I: IntoIterator<Item = String>,
{
    rsx! {
        for error in errors.into_iter() {
            {render_error(Some(error))}
        }
    }
}

/// Render the given success message if it is [Some].
pub fn render_success_message(message: Option<String>) -> Element {
    rsx! {
        if message.is_some() {
            div { class: "msg success-msg", "data-testid": "message-success", {message} }
        }
    }
}

/// Render the success message if the given result contains an [Ok] value and the error message otherwise.
pub fn render_request_result<T, E>(result_signal: Signal<Option<Result<T, E>>>) -> Element
where
    T: ToString + Clone,
    E: ToString + Clone,
{
    let result_value = result_signal.read().clone();
    match result_value {
        Some(result) => match result {
            Ok(success) => render_success_message(Some(success.to_string())),
            Err(error) => render_error(Some(error.to_string())),
        },
        None => rsx! {},
    }
}
