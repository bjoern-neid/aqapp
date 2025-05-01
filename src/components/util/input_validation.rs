use dioxus::{prelude::*};
use rust_i18n::t;

enum ValidatedInputType {
    TEXT,
}

#[component]
pub fn ValidatedTextInput(label: String, mut valid_value: Signal<Option<String>>, custom_error: Signal<String>) -> Element {
    let mut input_value = use_signal(|| valid_value().unwrap_or_default());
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

pub fn ValidatedFloatInput(label: String, mut valid_value: Signal<Option<f32>>, custom_error: Signal<String>, mut handler: impl FnMut(String, Signal<Option<f32>>, Signal<&str>) -> () + 'static) -> Element {
    let mut input_value = use_signal(|| valid_value().map(|v| v.to_string()).unwrap_or_default());
    let mut error = use_signal(|| "");
    let function = validate;

    rsx! {
        label {
            class: "input-label",
            {}
        }
        input {
            r#type: "number",
            value: "{input_value()}",
            oninput: move |event| {
                let input = event.value();
                input_value.set(input.clone());
                handler(input, valid_value, error);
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

#[component]
pub fn ValidatedFloatInput2(label: String, mut valid_value: Signal<Option<f32>>, custom_error: Signal<String>) -> Element {
    ValidatedFloatInput(label, valid_value, custom_error, validate)
}

fn validate(input: String, mut valid_value: Signal<Option<f32>>, mut error: Signal<&str>) -> () {
    let parsed_input = input.parse::<f32>();
    match parsed_input {
        Ok(float) => {
            valid_value.set(Some(float));
            error.set("");
        }
        Err(_e) => {
            valid_value.set(None);
            error.set("Value must be a floating point number");
        }
    }
}

// Idea: First approach can be function for each input type while accepting duplicate code - still better than more duplicate code each time input field is needed
// Afterwards it would be great if duplicate code could be minimized by having a private function (probably using generics) that returns the rsx! and is called
// by specific functions - still one function per input type
// Generic function probably always uses strings internally, specific function then parses string to desired type and updates error if parsing fails
// Specific validations are done in specific function, e.g. number range etc.

// Builder for each input type could be used to specify 
