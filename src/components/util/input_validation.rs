//! This module contains structs and functions to render reusable UI components used for input validation.

use crate::backend::persistency::esp::EspStatus;
use dioxus::prelude::*;
use num_traits::Num;
use rust_i18n::t;
use std::default;
use std::str::FromStr;
use validator::ValidationErrors;

#[derive(Clone, PartialEq, Default)]
// Describes possible types of an HTML text input
pub enum TextInputType {
    #[default]
    Text,
    Password,
}

impl TextInputType {
    // Returns the identifier for the input type used for the html type attribute.
    fn get_type_identifier(&self) -> String {
        match self {
            TextInputType::Text => "text".to_string(),
            TextInputType::Password => "password".to_string(),
        }
    }
}

/// Parameters passed to the [ValidatedTextInput] component.
#[derive(Clone, PartialEq)]
pub struct ValidatedTextInputParameters {
    label: String,
    valid_value: Signal<Option<String>>,
    required: bool,
    placeholder: String,
    min_length: Option<i32>,
    max_length: Option<i32>,
    data_testid: Option<String>,
    text_type: TextInputType,
}

impl ValidatedTextInputParameters {
    /// * `label` The label used for the input field.
    /// * `valid_value` A signal which contains the initial value when the input field is initialized. Contains [Some] if the input field contains a valid value or [None] if it is invalid.
    pub fn new(label: String, valid_value: Signal<Option<String>>) -> ValidatedTextInputParameters {
        ValidatedTextInputParameters {
            label,
            valid_value,
            required: true,
            placeholder: "".to_string(),
            min_length: None,
            max_length: None,
            data_testid: None,
            text_type: TextInputType::default(),
        }
    }

    /// If [false] is passed the input field allows an empty value. In this case [`ValidatedTextInputParameters::valid_value`] contains [None].
    /// By default the input field is required to be filled out.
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

    pub fn data_testid(&mut self, data_testid: &str) -> &mut Self {
        self.data_testid = Some(data_testid.to_string());
        self
    }

    pub fn text_type(&mut self, text_type: TextInputType) -> &mut Self {
        self.text_type = text_type;
        self
    }
}

/// A text input field which validates the input according to the given `parameters`.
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
            r#type: parameters.text_type.get_type_identifier(),
            required: parameters.required,
            minlength: parameters.min_length,
            maxlength: parameters.max_length,
            placeholder: parameters.placeholder,
            value: "{input_value()}",
            oninput: move |event| {
                let input = event.value();
                input_value.set(input.clone());
                if input.is_empty() {
                    parameters.valid_value.set(None);
                } else {
                    parameters.valid_value.set(Some(input))
                }
            },

            "data-testid": parameters.data_testid,
        }
    }
}

fn create_initial_value_string(initial_value: Signal<Option<String>>) -> String {
    initial_value().unwrap_or_default()
}

/// Parameters passed to the [ValidatedNumberInput] component.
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
    data_testid: Option<String>,
    initial_value: Option<T>,
}

impl<T> ValidatedNumberInputParameters<T>
where
    T: Num + Copy + ToString + FromStr + IntoAttributeValue + 'static,
{
    /// * `label` The label used for the input field.
    /// * `valid_value` A signal which contains the initial value when the input field is initialized. Contains [Some] if the input field contains a valid value or [None] if it is invalid.
    pub fn new(label: String, valid_value: Signal<Option<T>>) -> ValidatedNumberInputParameters<T> {
        ValidatedNumberInputParameters {
            label: label,
            valid_value: valid_value,
            required: true,
            placeholder: "".to_string(),
            min: None,
            max: None,
            step: "any".to_string(),
            data_testid: None,
            initial_value: None,
        }
    }

    /// If [false] is passed the input field allows an empty value. In this case [`ValidatedNumberInputParameters::valid_value`] contains [None].
    /// By default the input field is required to be filled out.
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

    // An initial value that is used for the input in case the value signal is [None].
    pub fn initial_value(&mut self, initial: T) -> &mut Self {
        self.initial_value = Some(initial);
        self
    }

    /// The step of which the input field value must be a multiple of. E.g. pass "1" to only allow whole numbers.
    pub fn step(&mut self, step: String) -> &mut Self {
        self.step = step;
        self
    }

    pub fn data_testid(&mut self, data_testid: &str) -> &mut Self {
        self.data_testid = Some(data_testid.to_string());
        self
    }
}

/// Render an input field which validates the numeric input according to the given `parameters`.
#[component]
pub fn ValidatedNumberInput<T: Num + Copy + ToString + FromStr + IntoAttributeValue + 'static>(
    parameters: ValidatedNumberInputParameters<T>,
) -> Element {
    let initial_value =
        create_initial_value_number(parameters.valid_value, parameters.initial_value);
    let mut input_value = use_signal(|| initial_value);

    // Set valid_value to initial value if no value is set yet
    use_effect(move || {
        if parameters.valid_value.peek().is_some() {
            return;
        }
        if let Some(initial) = parameters.initial_value {
            parameters.valid_value.set(Some(initial));
        }
    });

    // Update input field if valid_value changes
    use_effect(move || {
        (parameters.valid_value)();
        let new_value = create_initial_value_number(parameters.valid_value, None);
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
            "data-testid": parameters.data_testid,
        }
    }
}

fn create_initial_value_number<
    T: Num + Copy + ToString + FromStr + IntoAttributeValue + 'static,
>(
    valid_value: Signal<Option<T>>,
    initial_value: Option<T>,
) -> String {
    valid_value()
        .map(|v| v.to_string())
        .or(initial_value.map(|v| v.to_string()))
        .unwrap_or_default()
}

/// Returns a [Vec<String>] containing all validation messages present in the given `errors`.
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

/// Renders an indicator showing the availability status of an [Esp].
pub fn render_esp_status(status: EspStatus) -> Element {
    let status_text = status.as_string();
    let color_class = match status {
        EspStatus::Unknown => "background-gray",
        EspStatus::Checking => "background-blue",
        EspStatus::Available => "background-green",
        EspStatus::Unavailable => "background-red",
    };

    rsx! {
        td {
            div {
                class: "table-cell-content msg msg-small {color_class}",
                "data-testid": "esp-status-message",
                "{status_text}"
            }
        }
    }
}
