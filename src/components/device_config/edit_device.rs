use crate::components::input_validation::{
    ValidatedNumberInput, ValidatedNumberInputParameters, ValidatedTextInput,
    ValidatedTextInputParameters,
};
use dioxus::prelude::*;
use dioxus::signals::Signal;
use rust_i18n::t;

const NO_PIN_SELECTED: u8 = 0;

/// Represents a pin type on the ESP.
#[derive(Clone, Copy, PartialEq)]
pub enum PinType {
    Input,
    InputOutput,
}

impl PinType {
    /// Returns the pin numbers matching the [PinType].
    pub fn get_matching_pins(&self) -> Vec<u8> {
        match self {
            PinType::Input => {
                let mut input_pins = vec![6, 7];
                input_pins.extend(PinType::InputOutput.get_matching_pins());
                input_pins
            }
            PinType::InputOutput => {
                vec![
                    8, 9, 10, 11, 12, 13, 14, 16, 23, 24, 25, 26, 27, 28, 29, 30, 31, 33, 36, 37,
                ]
            }
        }
    }
}

/// Parameters passed to the [DeviceBaseAttributesInput] component. Allows passing the initial values and retrieving values set in the [DeviceBaseAttributesInput].
#[derive(Clone, PartialEq)]
pub struct DeviceBaseAttributesInputParameters {
    pub id: Signal<Option<u16>>,
    pub name: Signal<Option<String>>,
    pub pin_num: Signal<Option<u8>>,
    pub required_pin_type: PinType,
}

impl DeviceBaseAttributesInputParameters {
    pub fn new(
        id: Option<u16>,
        name: Option<String>,
        pin_num: Option<u8>,
        required_pin_type: PinType,
    ) -> Self {
        Self {
            id: use_signal(|| id),
            name: use_signal(|| name),
            pin_num: use_signal(|| pin_num),
            required_pin_type,
        }
    }
}

/// A component containing inputs for base attributes of a device connected to the ESP. Contains id, name, pin number.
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
        PinNumSelect { parameters }
    }
}

#[component]
fn PinNumSelect(parameters: DeviceBaseAttributesInputParameters) -> Element {
    let initially_selected_pin = (parameters.pin_num)().unwrap_or(NO_PIN_SELECTED);
    rsx! {
        label { class: "input-label", {t!("EditEspDevice_PinNum")} }
        select {
            onchange: move |event| {
                match event.parsed::<u8>() {
                    Ok(pin) => {
                        if pin != NO_PIN_SELECTED {
                            parameters.pin_num.set(Some(pin))
                        } else {
                            parameters.pin_num.set(None)
                        }
                    }
                    Err(_) => parameters.pin_num.set(None),
                }
            },
            option { value: NO_PIN_SELECTED, {t!("EditEspDevice_LabelSelectPinNum")} }
            {
                parameters
                    .required_pin_type
                    .get_matching_pins()
                    .iter()
                    .map(|pin| rsx! {
                        option {
                            key: "{pin}",
                            value: "{pin}",
                            initial_selected: "{initially_selected_pin == *pin}",
                            "{pin}"
                        }
                    })
            }
        }
    }
}
