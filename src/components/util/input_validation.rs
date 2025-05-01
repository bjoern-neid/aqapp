use std::any::Any;

use dioxus::{prelude::*};
use rust_i18n::t;

pub enum ValidatedInputType {
    TEXT,
    FLOAT,
}

impl ValidatedInputType {
    fn get_type_specifier(&self) -> &str {
        match self {
            ValidatedInputType::TEXT => "text",
            ValidatedInputType::FLOAT => "number",
        }
    } 
}

#[component]
pub fn ValidatedTextInput(label: String, mut valid_value: Signal<Option<String>>, custom_error: Signal<String>) -> Element {
    create_validated_input(label, ValidatedInputType::TEXT, valid_value, custom_error, validate_string, create_initial_value_string)
}

fn validate_string(input: String, mut valid_value: Signal<Option<String>>, mut error: Signal<&str>) -> () {
    if input.is_empty() {
        error.set("Value must not be empty");
        valid_value.set(None);
    }
    else {
        error.set("");
        valid_value.set(Some(input));
    }
}

fn create_initial_value_string(initial_value: Signal<Option<String>>) -> String {
    initial_value().unwrap_or_default()
}

#[component]
pub fn ValidatedFloatInput(label: String, mut valid_value: Signal<Option<f32>>, custom_error: Signal<String>) -> Element {
    create_validated_input(label, ValidatedInputType::FLOAT, valid_value, custom_error, validate_float, create_initial_value_float)
}

fn validate_float(input: String, mut valid_value: Signal<Option<f32>>, mut error: Signal<&str>) -> () {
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

fn create_initial_value_float(initial_value: Signal<Option<f32>>) -> String {
    initial_value().map(|v| v.to_string()).unwrap_or_default()
}

fn create_validated_input<T: Any>(label: String, type_specifier: ValidatedInputType, valid_value: Signal<Option<T>>, custom_error: Signal<String>, mut oninput: impl FnMut(String, Signal<Option<T>>, Signal<&str>) -> () + 'static, 
    create_initial_value: impl FnOnce(Signal<Option<T>>) -> String + 'static) -> Element {

    let initial_string_value = create_initial_value(valid_value);
    let type_string = type_specifier.get_type_specifier();
    let mut input_value = use_signal(|| initial_string_value);
    let error = use_signal(|| "");

    rsx! {
        label {
            class: "input-label",
            {label}
        }
        input {
            r#type: "{type_string}",
            value: "{input_value()}",
            oninput: move |event| {
                let input = event.value();
                input_value.set(input.clone());
                oninput(input, valid_value, error);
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

// Idea: First approach can be function for each input type while accepting duplicate code - still better than more duplicate code each time input field is needed
// Afterwards it would be great if duplicate code could be minimized by having a private function (probably using generics) that returns the rsx! and is called
// by specific functions - still one function per input type
// Generic function probably always uses strings internally, specific function then parses string to desired type and updates error if parsing fails
// Specific validations are done in specific function, e.g. number range etc.

// Builder for each input type could be used to specify 
