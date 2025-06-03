use crate::components::input_validation::{
    ValidatedNumberInput, ValidatedNumberInputParameters, ValidatedTextInput,
    ValidatedTextInputParameters,
};
use dioxus::prelude::*;
use dioxus::signals::Signal;
use rust_i18n::t;

#[derive(Clone, PartialEq)]
pub struct DeviceBaseAttributesInputParameters {
    pub id: Signal<Option<u16>>,
    pub name: Signal<Option<String>>,
}

impl DeviceBaseAttributesInputParameters {
    pub fn new(id: Option<u16>, name: Option<String>) -> Self {
        Self {
            id: use_signal(|| id),
            name: use_signal(|| name),
        }
    }
}

#[component]
pub fn DeviceBaseAttributesInput(parameters: DeviceBaseAttributesInputParameters) -> Element {
    let id_input_params =
        ValidatedNumberInputParameters::new(t!("EditEspDevice_Id").to_string(), parameters.id)
            .min(0)
            .step("1".to_string())
            .clone();

    let name_input_params =
        ValidatedTextInputParameters::new(t!("EditEspDevice_Name").to_string(), parameters.name)
            .required(false)
            .clone();

    rsx! {
        ValidatedNumberInput { parameters: id_input_params }
        ValidatedTextInput { parameters: name_input_params }
    }
}
