use crate::backend::persistency::esp::EspStatus;
use dioxus::prelude::*;
use num_traits::Num;
use rust_i18n::t;
use std::fmt::Display;
use std::str::FromStr;
use validator::ValidationErrors;

#[derive(Clone, PartialEq)]
pub struct ValidatedTextInputParameters {
    label: String,
    valid_value: Signal<Option<String>>,
    required: bool,
    placeholder: String,
    min_length: Option<i32>,
    max_length: Option<i32>,
}

impl ValidatedTextInputParameters {
    pub fn new(label: String, valid_value: Signal<Option<String>>) -> ValidatedTextInputParameters {
        ValidatedTextInputParameters {
            label: label,
            valid_value: valid_value,
            required: true,
            placeholder: "".to_string(),
            min_length: None,
            max_length: None,
        }
    }

    pub fn required(&mut self, required: bool) -> &mut Self {
        self.required = required;
        self.placeholder = t!("EditAquarium_Optional").to_string();
        self
    }

    pub fn min_length(&mut self, min_length: i32) -> &mut Self {
        self.min_length = Some(min_length);
        self
    }

    pub fn max_length(&mut self, max_length: i32) -> &mut Self {
        self.max_length = Some(max_length);
        self
    }
}

#[component]
pub fn ValidatedTextInput(parameters: ValidatedTextInputParameters) -> Element {
    let initial_value = create_initial_value_string(parameters.valid_value);
    let mut input_value = use_signal(|| initial_value);

    // Update input field if valid_value changes
    use_effect(move || {
        (parameters.valid_value)();
        let new_value = create_initial_value_string(parameters.valid_value);
        input_value.set(new_value);
    });

    rsx! {
        label { class: "input-label", {parameters.label} }
        input {
            r#type: "text",
            required: parameters.required,
            minlength: parameters.min_length,
            maxlength: parameters.max_length,
            placeholder: parameters.placeholder,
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
pub struct ValidatedNumberInputParameters<T>
where
    T: Num + Copy + ToString + FromStr + IntoAttributeValue + 'static,
{
    label: String,
    valid_value: Signal<Option<T>>,
    required: bool,
    placeholder: String,
    min: Option<T>,
    max: Option<T>,
    step: String,
}

impl<T> ValidatedNumberInputParameters<T>
where
    T: Num + Copy + ToString + FromStr + IntoAttributeValue + 'static,
{
    pub fn new(label: String, valid_value: Signal<Option<T>>) -> ValidatedNumberInputParameters<T> {
        ValidatedNumberInputParameters {
            label: label,
            valid_value: valid_value,
            required: true,
            placeholder: "".to_string(),
            min: None,
            max: None,
            step: "any".to_string(),
        }
    }

    pub fn required(&mut self, required: bool) -> &mut Self {
        self.required = required;
        self.placeholder = t!("EditAquarium_Optional").to_string();
        self
    }

    pub fn min(&mut self, min: T) -> &mut Self {
        self.min = Some(min);
        self
    }

    pub fn max(&mut self, max: T) -> &mut Self {
        self.max = Some(max);
        self
    }

    pub fn step(&mut self, step: String) -> &mut Self {
        self.step = step;
        self
    }
}

#[component]
pub fn ValidatedNumberInput<T: Num + Copy + ToString + FromStr + IntoAttributeValue + 'static>(
    parameters: ValidatedNumberInputParameters<T>,
) -> Element {
    let initial_value = create_initial_value_number(parameters.valid_value);
    let mut input_value = use_signal(|| initial_value);

    // Update input field if valid_value changes
    use_effect(move || {
        (parameters.valid_value)();
        let new_value = create_initial_value_number(parameters.valid_value);
        input_value.set(new_value);
    });

    rsx! {
        label { class: "input-label", {parameters.label} }
        input {
            r#type: "number",
            required: parameters.required,
            placeholder: parameters.placeholder,
            min: parameters.min,
            max: parameters.max,
            step: parameters.step,
            value: "{input_value()}",
            oninput: move |event| {
                let input = event.value();
                input_value.set(input.clone());
                match event.parsed::<T>() {
                    Ok(number) => parameters.valid_value.set(Some(number)),
                    Err(_) => parameters.valid_value.set(None),
                }
            },
        }
    }
}

fn create_initial_value_number<
    T: Num + Copy + ToString + FromStr + IntoAttributeValue + 'static,
>(
    initial_value: Signal<Option<T>>,
) -> String {
    initial_value().map(|v| v.to_string()).unwrap_or_default()
}

pub fn retrieve_validation_messages(errors: &ValidationErrors) -> Vec<String> {
    let mut messages: Vec<String> = Vec::new();
    errors
        .field_errors()
        .values()
        .flat_map(|vec| vec.iter())
        .map(|error| error.message.clone())
        .filter(|opt| opt.is_some())
        .map(|opt| opt.unwrap())
        .for_each(|msg| messages.push(msg.to_string()));
    messages
}

pub fn render_esp_status(status: EspStatus) -> Element {
    let status_text = status.as_string();
    let color_class = match status {
        EspStatus::Unknown => "background-gray",
        EspStatus::Available => "background-green",
        EspStatus::Unavailable => "background-red",
    };

    rsx! {
        td {
            div { class: "table-cell-content msg msg-small {color_class}", "{status_text}" }
        }
    }
}
