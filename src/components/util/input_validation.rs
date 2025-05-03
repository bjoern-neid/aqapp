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

#[derive(Clone, PartialEq)]
pub struct ValidatedTextInputParameters {
    label: String,
    valid_value: Signal<Option<String>>,
    required: bool,
}

impl ValidatedTextInputParameters {

    pub fn new(label: String, valid_value: Signal<Option<String>>) -> ValidatedTextInputParameters {
        ValidatedTextInputParameters {
            label: label,
            valid_value: valid_value,
            required: true,
        }
    }

    pub fn required(&mut self, required: bool) -> &mut Self {
        self.required = required;
        self
    }

}

#[component]
pub fn ValidatedTextInput(parameters: ValidatedTextInputParameters) -> Element {
    let initial_value = create_initial_value_string(parameters.valid_value);
    let mut input_value = use_signal(|| initial_value);
    let placeholder_text = match parameters.required {
        true => "".to_string(),
        false => t!("EditAquarium_Optional").to_string()
    };

    rsx! {
        label {
            class: "input-label",
            {parameters.label}
        }
        input {
            r#type: "text",
            required: parameters.required,
            placeholder: "{placeholder_text}",
            value: "{input_value()}",
            oninput: move |event| {
                let input = event.value();
                input_value.set(input.clone());
                parameters.valid_value.set(Some(input))
            },
        }
    }
}

fn create_initial_value_string(initial_value: Signal<Option<String>>) -> String {
    initial_value().unwrap_or_default()
}

#[derive(Clone, PartialEq)]
pub struct ValidatedFloatInputParameters {
    label: String,
    valid_value: Signal<Option<f32>>,
    required: bool,
}

impl ValidatedFloatInputParameters {

    pub fn new(label: String, valid_value: Signal<Option<f32>>) -> ValidatedFloatInputParameters {
        ValidatedFloatInputParameters {
            label: label,
            valid_value: valid_value,
            required: true,
        }
    }

    pub fn required(&mut self, required: bool) -> &mut Self {
        self.required = required;
        self
    }

}

#[component]
pub fn ValidatedFloatInput(parameters: ValidatedFloatInputParameters) -> Element {
    let initial_value = create_initial_value_float(parameters.valid_value);
        let mut input_value = use_signal(|| initial_value);
        let placeholder_text = match parameters.required {
            true => "".to_string(),
            false => t!("EditAquarium_Optional").to_string()
        };

        rsx! {
        label {
            class: "input-label",
            {parameters.label}
        }
        input {
            r#type: "number",
            required: parameters.required,
            placeholder: "{placeholder_text}",
            value: "{input_value()}",
            oninput: move |event| {
                let input = event.value();
                input_value.set(input.clone());
                match event.parsed::<f32>() {
                    Ok(number) => parameters.valid_value.set(Some(number)),
                    Err(_) => parameters.valid_value.set(None)
                }
            },
        }
    }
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
