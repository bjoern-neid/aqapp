use dioxus::prelude::*;

pub fn render_error_view(message: String) -> Element {
    rsx! {
        div {
            class: "error-msg",
            {message}
        }
    }
}