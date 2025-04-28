use dioxus::prelude::*;
use rust_i18n::t;

enum ValidatedInputType {
    TEXT,
}

#[component]
pub fn ValidatedTextInput(label: String, mut input_value: Signal<String>, mut valid_value: Signal<Option<String>>, custom_error: Signal<String>) -> Element {
    let mut error = use_signal(|| "");

    rsx! {
        label {
            class: "input-label",
            {label}
        }
        input {
            r#type: "text",
            value: "{input_value()}",
            oninput: move |event| {
                let input = event.value();
                input_value.set(input.clone());
                if input.is_empty() {
                    error.set("Value must not be empty");
                    valid_value.set(None);
                }
                else {
                    error.set("");
                    valid_value.set(Some(input));
                }
            },
        }

        if !error().is_empty() {
            div {
                class: "input-validation-error",
                "{error()}"
            }
        }

        if !custom_error().is_empty() {
            div {
                class: "input-validation-error",
                "{custom_error()}"
            }
        }

    }
}

