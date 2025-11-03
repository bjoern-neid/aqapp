//! This module contains structs and reusable UI components used by edit views for multiple device types.

use crate::backend::calculations::device_config::get_max_output_num;
use crate::backend::persistency::device_config::{
    get_device_config_or_default, get_device_configs_from_context, get_existing_device_ids,
    get_pins_occupied_by_demultiplexers,
};
use crate::components::commons::Checkbox;
use crate::components::input_validation::{
    ValidatedNumberInput, ValidatedNumberInputParameters, ValidatedTextInput,
    ValidatedTextInputParameters,
};
use crate::components::NotificationTargetsCheckboxSelect;
use aqlib::schemas::devices::demultiplexer::Demultiplexer;
use aqlib::schemas::devices::Devices;
use dioxus::prelude::*;
use dioxus::signals::Signal;
use rust_i18n::t;
use std::collections::HashMap;

const NO_PIN_SELECTED: u8 = u8::MAX;
const NO_DEMULTIPLEXER_SELECTED: u16 = u16::MAX;
const MAX_RECOMMENDED_DEVICE_ID: u16 = 1000;

/// Represents a pin type on the ESP.
#[derive(Clone, Copy, PartialEq)]
pub enum PinType {
    Input,
    InputOutput,
    ADC,
}

impl PinType {
    /// Returns the GPIO pin numbers matching the [PinType].
    pub fn get_matching_pins(&self) -> Vec<u8> {
        match self {
            PinType::Input => {
                let mut input_pins = PinType::InputOutput.get_matching_pins();
                // Only input, no output
                input_pins.extend([34, 35, 36, 39]);
                input_pins
            }
            PinType::InputOutput => {
                vec![
                    2, 4, 5, 13, 14, 15, 16, 17, 18, 19, 21, 22, 23, 25, 26, 27, 32, 33,
                ]
            }
            PinType::ADC => {
                vec![2, 4, 13, 14, 15, 25, 26, 27, 32, 33, 34, 35, 36, 37, 38, 39]
            }
        }
    }
}

/// Parameters passed to the [DeviceIdAndNameInput] component. Allows passing the initial values and retrieving values set in the [DeviceIdAndNameInput].
#[derive(Clone, PartialEq)]
pub struct DeviceIdAndNameInputParameters {
    pub id: Signal<Option<u16>>,
    pub name: Signal<Option<String>>,
    pub esp_id: String,
    pub original_device_id: Option<u16>,
    pub error: Signal<Option<String>>,
}

impl DeviceIdAndNameInputParameters {
    pub fn new(id: Option<u16>, name: Option<String>, esp_id: String) -> Self {
        Self {
            id: use_signal(|| id),
            name: use_signal(|| name),
            esp_id,
            original_device_id: id,
            error: use_signal(|| None),
        }
    }
}

/// Parameters passed to the [DeviceBaseAttributesInput] component. Allows passing the initial values and retrieving values set in the [DeviceBaseAttributesInput].
#[derive(Clone, PartialEq)]
pub struct DeviceBaseAttributesInputParameters {
    pub id_and_name: DeviceIdAndNameInputParameters,
    pub pin_parameters: PinParameters,
    pub demultiplexer_parameters: DemultiplexerParameters,
    pub error: Signal<Option<String>>,
}

impl DeviceBaseAttributesInputParameters {
    /// * `id` The unique id of the device
    /// * `name` The name of the device
    /// * `pin_num` The GPIO pin nubmer of the device (if set)
    /// * `required_pin_type` The [PinType] required by the device
    /// * `available_demultiplexers` The demultiplexers available to be used with the device
    /// * `esp_id` The id of the [Esp] the device is connected to
    /// Creates a new instance without allowing to select a demultiplexer instead of a pin number
    pub fn new(
        id: Option<u16>,
        name: Option<String>,
        pin_num: Option<u8>,
        required_pin_type: PinType,
        available_demultiplexers: Vec<Demultiplexer>,
        esp_id: String,
    ) -> Self {
        let occupied_pins = get_pins_occupied_by_demultiplexers(available_demultiplexers.clone());
        Self {
            id_and_name: DeviceIdAndNameInputParameters::new(id, name, esp_id),
            pin_parameters: PinParameters::new_with_occupied_pins(
                use_signal(|| pin_num),
                required_pin_type,
                occupied_pins,
            ),
            demultiplexer_parameters: DemultiplexerParameters::new(
                None,
                None,
                available_demultiplexers,
                false,
            ),
            error: use_signal(|| None),
        }
    }

    /// * `id` The unique id of the device
    /// * `name` The name of the device
    /// * `pin_num` The GPIO pin nubmer of the device (if set)
    /// * `required_pin_type` The [PinType] required by the device
    /// * `demultiplexer_id` The demultiplexer the device is connected to (if set)
    /// * `demultiplexer_output_num` The output number of the demultiplexer the device is connected to (if set)
    /// * `available_demultiplexers` The demultiplexers available to be used with the device
    /// * `esp_id` The id of the [Esp] the device is connected to
    /// Creates a new instance which allows to select a demultiplexer instead of a pin number
    pub fn new_with_demultiplexer(
        id: Option<u16>,
        name: Option<String>,
        pin_num: Option<u8>,
        required_pin_type: PinType,
        demultiplexer_id: Option<u16>,
        demultiplexer_output_num: Option<u16>,
        available_demultiplexers: Vec<Demultiplexer>,
        esp_id: String,
    ) -> Self {
        let occupied_pins = get_pins_occupied_by_demultiplexers(available_demultiplexers.clone());
        Self {
            id_and_name: DeviceIdAndNameInputParameters::new(id, name, esp_id),
            pin_parameters: PinParameters::new_with_occupied_pins(
                use_signal(|| pin_num),
                required_pin_type,
                occupied_pins,
            ),
            demultiplexer_parameters: DemultiplexerParameters::new(
                demultiplexer_id,
                demultiplexer_output_num,
                available_demultiplexers,
                true,
            ),
            error: use_signal(|| None),
        }
    }
}

/// Parameters passed to the [PinNumSelect] component. Allows passing the initial values and retrieving values set in the [PinNumSelect].
#[derive(Clone, PartialEq)]
pub struct PinParameters {
    pub pin_num: Signal<Option<u8>>,
    required_pin_type: PinType,
    occupied_pins: Vec<u8>,
}

impl PinParameters {
    /// Create a new instance. All pins are available for selection in the respective [PinNumSelect].
    pub fn new(pin_num: Option<u8>, required_pin_type: PinType) -> Self {
        Self {
            pin_num: use_signal(|| pin_num),
            required_pin_type,
            occupied_pins: Vec::new(),
        }
    }

    /// Create a new instance.The `occupied_pins` are not available for selection in the respective [PinNumSelect].
    pub fn new_with_occupied_pins(
        pin_num: Signal<Option<u8>>,
        required_pin_type: PinType,
        occupied_pins: Vec<u8>,
    ) -> Self {
        Self {
            pin_num,
            required_pin_type,
            occupied_pins,
        }
    }
}

/// Parameters passed to the [DemultiplexerDataInput] component. Allows passing the initial values and retrieving values set in the [PinNDemultiplexerDataInputumSelect].
#[derive(Clone, PartialEq)]
pub struct DemultiplexerParameters {
    pub demultiplexer_id: Signal<Option<u16>>,
    pub output_num: Signal<Option<u16>>,
    pub available_demultiplexers: Signal<Vec<Demultiplexer>>,
    pub demultiplexer_used: Signal<bool>,
    pub demultiplexer_allowed: bool,
}

impl DemultiplexerParameters {
    pub fn new(
        demultiplexer_id: Option<u16>,
        output_num: Option<u16>,
        available_demultiplexers: Vec<Demultiplexer>,
        demultiplexer_allowed: bool,
    ) -> Self {
        Self {
            demultiplexer_id: use_signal(|| demultiplexer_id),
            output_num: use_signal(|| output_num),
            available_demultiplexers: use_signal(|| available_demultiplexers),
            demultiplexer_used: use_signal(|| demultiplexer_id.is_some()),
            demultiplexer_allowed,
        }
    }
}

/// Renders a component with input fields to set the id and name of a device.
#[component]
pub fn DeviceIdAndNameInput(parameters: DeviceIdAndNameInputParameters) -> Element {
    let device_configs_signal = get_device_configs_from_context();
    let recommended_id = get_next_allowed_device_id(&parameters.esp_id, device_configs_signal);
    let id_input_params =
        ValidatedNumberInputParameters::new(t!("EditEspDevice_Id").to_string(), parameters.id)
            .initial_value(recommended_id)
            .min(0)
            .step("1".to_string())
            .data_testid("input-device-id")
            .clone();

    let name_input_params =
        ValidatedTextInputParameters::new(t!("EditEspDevice_Name").to_string(), parameters.name)
            .data_testid("input-device-name")
            .clone();

    // Validate unique id
    use_effect(move || {
        let current_id_option = (parameters.id)();
        if current_id_option.is_none() {
            parameters.error.set(None);
            return;
        }
        let current_id = current_id_option.unwrap();
        if let Some(original_id) = parameters.original_device_id {
            if original_id == current_id {
                parameters.error.set(None);
                return;
            }
        }

        let devices = get_device_config_or_default(&parameters.esp_id, &device_configs_signal);

        let existing_ids = get_existing_device_ids(&devices);
        if existing_ids.contains(&current_id) {
            parameters.error.set(Some(
                t!("EditEspDevice_ErrorIdAlreadyExists", id = current_id).to_string(),
            ));
            return;
        }

        parameters.error.set(None);
    });

    rsx! {
        ValidatedNumberInput { parameters: id_input_params }
        ValidatedTextInput { parameters: name_input_params }
    }
}

/// Returns the smallest unused device id for the given ESP and device configuration
fn get_next_allowed_device_id(
    esp_id: &str,
    device_configs_signal: Signal<HashMap<String, Devices>>,
) -> u16 {
    let devices = get_device_config_or_default(esp_id, &device_configs_signal);
    let existing_ids = get_existing_device_ids(&devices);
    for id in 0..MAX_RECOMMENDED_DEVICE_ID + 1 {
        if !existing_ids.contains(&id) {
            return id;
        }
    }
    0
}

/// A component containing inputs for base attributes of a device connected to the ESP. Contains id, name, pin number.
#[component]
pub fn DeviceBaseAttributesInput(parameters: DeviceBaseAttributesInputParameters) -> Element {
    let demultiplexer_allowed = parameters.pin_parameters.required_pin_type == PinType::Input;
    // On render verify selected demultiplexer still exists
    let parameters_signal = use_signal(|| parameters);
    use_effect(move || {
        verify_availability_of_selected_demultiplexer(&mut parameters_signal());
    });

    // Reset pin num / demultiplexer on checkbox change
    use_effect(move || {
        let current_demux_used = (parameters_signal()
            .demultiplexer_parameters
            .demultiplexer_used)();
        match current_demux_used {
            true => {
                parameters_signal().pin_parameters.pin_num.set(None);
            }
            false => {
                parameters_signal()
                    .demultiplexer_parameters
                    .demultiplexer_id
                    .set(None);
                parameters_signal()
                    .demultiplexer_parameters
                    .output_num
                    .set(None);
            }
        }
    });

    let mut validate_demux_output_num = move || {
        let demux_id = (parameters_signal()
            .demultiplexer_parameters
            .demultiplexer_id)();
        let demux_output_num = (parameters_signal().demultiplexer_parameters.output_num)();

        if let (Some(id), Some(output_num)) = (demux_id, demux_output_num) {
            let available_demultiplexers = (parameters_signal()
                .demultiplexer_parameters
                .available_demultiplexers)();
            let demultiplexer = available_demultiplexers.iter().find(|demux| demux.id == id);
            if let Some(demux) = demultiplexer {
                let max_output_num = get_max_output_num(demux);
                if output_num > max_output_num {
                    parameters_signal().error.set(Some(
                        t!(
                            "EditEspDevice_ErrorDemultiplexerOutputNumTooHigh",
                            max_output_num = max_output_num
                        )
                        .to_string(),
                    ));
                    return false;
                }
            }
        }
        true
    };

    // Update error message
    use_effect(move || {
        if let Some(error) = (parameters_signal().id_and_name.error)() {
            parameters_signal().error.set(Some(error));
            return;
        }

        let pin_num = (parameters_signal().pin_parameters.pin_num)();
        let demux_id = (parameters_signal()
            .demultiplexer_parameters
            .demultiplexer_id)();

        match (parameters_signal()
            .demultiplexer_parameters
            .demultiplexer_used)()
        {
            true => {
                if demux_id.is_none() {
                    parameters_signal().error.set(Some(
                        t!("EditEspDevice_ErrorDemultiplexerRequired").to_string(),
                    ));
                    return;
                }
            }
            false => {
                if pin_num.is_none() {
                    parameters_signal()
                        .error
                        .set(Some(t!("EditEspDevice_ErrorPinNumRequired").to_string()));
                    return;
                }
            }
        }
        if !validate_demux_output_num() {
            return;
        }
        parameters_signal().error.set(None);
    });

    rsx! {
        DeviceIdAndNameInput { parameters: parameters_signal().id_and_name }
        if parameters_signal().demultiplexer_parameters.demultiplexer_allowed {
            Checkbox {
                checked: parameters_signal().demultiplexer_parameters.demultiplexer_used,
                label: t!("EditEspDevice_ConnectToDemultiplexer").to_string(),
            }
        }
        if (parameters_signal().demultiplexer_parameters.demultiplexer_used)() {
            DemultiplexerDataInput { parameters: parameters_signal().demultiplexer_parameters }
        } else {
            PinNumSelect {
                parameters: parameters_signal().pin_parameters,
                label: t!("EditEspDevice_PinNum").to_string(),
                data_testid: "select-device-pin-num".to_string(),
            }
        }
    }
}

/// Checks whether the demultiplexer set in `parameters.demultiplexer_parameters` is still available. If it is unavailable, resets the demultiplexer configuration.
fn verify_availability_of_selected_demultiplexer(
    parameters: &mut DeviceBaseAttributesInputParameters,
) {
    let demultiplexer_id = (parameters.demultiplexer_parameters.demultiplexer_id)
        .peek()
        .clone();
    if let Some(demux_id) = demultiplexer_id {
        let available_demux_ids: Vec<u16> = parameters
            .demultiplexer_parameters
            .available_demultiplexers
            .iter()
            .map(|demux| demux.id)
            .collect();
        if !available_demux_ids.contains(&demux_id) {
            parameters
                .demultiplexer_parameters
                .demultiplexer_used
                .set(false);
            parameters
                .demultiplexer_parameters
                .demultiplexer_id
                .set(None);
        }
    }
}

#[component]
fn DemultiplexerDataInput(parameters: DemultiplexerParameters) -> Element {
    let initially_selected_demux_id =
        (parameters.demultiplexer_id)().unwrap_or(NO_DEMULTIPLEXER_SELECTED);
    let output_num_parameters = ValidatedNumberInputParameters::new(
        t!("EditEspDevice_DemultiplexerOutputNumber").to_string(),
        parameters.output_num,
    )
    .step("1".to_string())
    .min(0)
    .data_testid("input-demultiplexer-output-number")
    .clone();

    rsx! {
        label { class: "input-label", {t!("EditEspDevice_LabelDemultiplexer")} }
        select {
            onchange: move |event| {
                match event.parsed::<u16>() {
                    Ok(demux_id) => {
                        if demux_id != NO_DEMULTIPLEXER_SELECTED {
                            parameters.demultiplexer_id.set(Some(demux_id))
                        } else {
                            parameters.demultiplexer_id.set(None)
                        }
                    }
                    Err(_) => parameters.demultiplexer_id.set(None),
                }
            },
            "data-testid": "select-demultiplexer",
            option {
                value: NO_DEMULTIPLEXER_SELECTED,
                "data-testid": "option-demultiplexer-none-selected",
                {t!("EditEspDevice_LabelSelectDemultiplexer")}
            }
            {
                parameters
                    .available_demultiplexers
                    .iter()
                    .map(|demux| {
                        let option_text = format!(
                            "{name} ({id})",
                            name = demux.name,
                            id = demux.id,
                        );
                        rsx! {
                            option {
                                key: "{demux.id}",
                                value: "{demux.id}",
                                initial_selected: "{initially_selected_demux_id == demux.id}",
                                "{option_text}"
                            }
                        }
                    })
            }
        }
        ValidatedNumberInput { parameters: output_num_parameters }
    }
}

/// Render a select which allows selecting a GPIO pin which has a type compatible with `PinParameters::required_pin_type`.
#[component]
pub fn PinNumSelect(parameters: PinParameters, label: String, data_testid: String) -> Element {
    let initially_selected_pin = get_initially_selected_pin(&parameters);

    // Unset pin if it can not be selected
    use_effect(move || {
        if initially_selected_pin == NO_PIN_SELECTED {
            parameters.pin_num.set(None);
        }
    });

    rsx! {
        label { class: "input-label", {label} }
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
            "data-testid": data_testid,
            option {
                value: NO_PIN_SELECTED,
                "data-testid": "option-no-pin-selected",
                {t!("EditEspDevice_LabelSelectPinNum")}
            }
            {
                parameters
                    .required_pin_type
                    .get_matching_pins()
                    .iter()
                    .map(|pin| {
                        let pin_label = format!("GPIO {}", pin);
                        rsx! {
                            option {
                                key: "{pin}",
                                value: "{pin}",
                                disabled: "{parameters.occupied_pins.contains(pin)}",
                                initial_selected: "{initially_selected_pin == *pin}",
                                "data-testid": "option-pin-".to_owned() + &pin.to_string(),
                                "{pin_label}"
                            }
                        }
                    })
            }
        }
    }
}

fn get_initially_selected_pin(parameters: &PinParameters) -> u8 {
    if let Some(pin) = (parameters.pin_num)() {
        if parameters
            .required_pin_type
            .get_matching_pins()
            .contains(&pin)
        {
            return pin;
        }
    }
    NO_PIN_SELECTED
}

/// Contains values and signals to edit the notification settings of a device.
#[derive(Props, PartialEq, Clone)]
pub struct DeviceNotificationSettings {
    /// The id of the ESP of which notification targets are available for selection
    pub esp_id: String,
    /// Signal containing the preferred notification targets for the device
    pub preferred_notification_targets: Signal<Vec<u8>>,
    /// Signal containing whether or not to suppress notifications for the device
    pub suppress_notifications: Signal<bool>,
}

impl DeviceNotificationSettings {
    /// Creates a new instance of the settings with the given initial values.
    pub fn new(
        esp_id: String,
        initial_preferred_notification_targets: Vec<u8>,
        initial_suppress_notifications: bool,
    ) -> Self {
        DeviceNotificationSettings {
            esp_id,
            preferred_notification_targets: use_signal(|| initial_preferred_notification_targets),
            suppress_notifications: use_signal(|| initial_suppress_notifications),
        }
    }
}

/// Renders a selection to choose the preferred notification targets for a device as well as the option to suppress notifications.
/// * `notification_settings` Contains the initially used notification settings. Updated on selection changes.
#[component]
pub fn NotificationSettings(notification_settings: DeviceNotificationSettings) -> Element {
    rsx! {
        label { class: "input-label", {t!("EditEspDevice_PreferredNotificationTargets")} }
        NotificationTargetsCheckboxSelect {
            esp_id: notification_settings.esp_id,
            selected_targets: notification_settings.preferred_notification_targets,
        }
        Checkbox {
            checked: notification_settings.suppress_notifications,
            label: t!("EditEspDevice_SuppressNotifications").to_string(),
        }
    }
}
