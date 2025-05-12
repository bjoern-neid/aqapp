use dioxus::prelude::*;
use rust_i18n::t;

pub fn render_error_view(message: String) -> Element {
    rsx! {
        div {
            class: "view-container",
            div {
                class: "view-content",
                div {
                    class: "msg error-msg",
                    {message}
                }
            }
        }
    }
}

pub fn render_load_screen() -> Element {
    rsx! {
        div {
            class: "view-container",
            div {
                class: "view-content",
                div{
                    class: "msg info-msg",
                    {t!("ErrorHandling_MsgLoading")}
                }
            }
        }
    }
}
