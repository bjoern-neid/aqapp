//! This module contains components used to edit an [Event].

use crate::components::commons::JsonEditor;
use crate::components::error_handling::render_info_message;
use crate::components::input_validation::{ValidatedNumberInput, ValidatedNumberInputParameters};
use crate::components::persistency::{AquariumHintParameters, AquariumHints};
use crate::components::{DS18B20NodeSelect, DeviceType, TargetDeviceSelect};
use aqlib::api_error::APIError;
use aqlib::schemas::event::Event;
use aqlib::schemas::event::and_event::AndEvent;
use aqlib::schemas::event::clock_event::ClockEvent;
use aqlib::schemas::event::ds18b20_temperature_event::DS18B20TemperatureEvent;
use aqlib::schemas::event::event_operator::EventOperator;
use aqlib::schemas::event::event_type::EventType;
use aqlib::schemas::event::frequency::Frequency;
use aqlib::schemas::event::not_event::NotEvent;
use aqlib::schemas::event::or_event::OrEvent;
use aqlib::schemas::event::simple_sensor_high_event::SimpleSensorHighEvent;
use aqlib::schemas::event::simple_sensor_low_event::SimpleSensorLowEvent;
use aqlib::schemas::event::tds_sensor_value_event::TDSSensorValueEvent;
use aqlib::units::{DegreesCelsius, PartsPerMillion, Second};
use chrono::{Datelike, Duration, Local, NaiveDate, NaiveDateTime, NaiveTime, Timelike};
use dioxus::prelude::*;
use rust_i18n::t;
use strum::IntoEnumIterator;

const CLOCK_EVENT_FREQUENCY_MIN: i64 = 1;
const DATETIME_FORMAT: &str = "%Y-%m-%dT%H:%M";
const DS18B20_TEMPERATURE_THRESHOLD_MIN: DegreesCelsius = 1.;
const DS18B20_TEMPERATURE_THRESHOLD_MAX: DegreesCelsius = 70.;
const EVENT_TIMEOUT_MIN: Second = 1;
const EVENT_TIMEOUT_DEFAULT: Second = 120;
const TDS_THRESHOLD_MIN: PartsPerMillion = 0.0;
const DEVICE_SPECIFIC_EVENTS: [EventType; 4] = [
    EventType::DS18B20TemperatureEvent,
    EventType::SimpleSensorHighEvent,
    EventType::SimpleSensorLowEvent,
    EventType::TDSSensorValueEvent,
];

/// Renders input fields  to edit the given [Action]. They are dynamically rendered based on [`Action::action_type`].
/// * `event_to_edit` The event which shall be edited.
/// * `valid_event_signal` [Signal] containing the edited [Event] if it is valid.
/// * `esp_id` The id of the [Esp] on which the event will triggered.
/// * `errors_signal` Signal which is used by parent view to display error messages.
#[component]
pub fn EventInput(
    event_to_edit: Event,
    valid_event_signal: Signal<Option<Event>>,
    esp_id: String,
    errors_signal: Signal<Vec<String>>,
) -> Element {
    dioxus::logger::tracing::info!("{:?}", event_to_edit.clone());
    // Needed for the first render of the view if the event to edit comes from the JSON editor. Is reset to default event after first render.
    let mut initial_valid_event = use_signal(|| event_to_edit.clone());
    // Necessary in order to continue editing an incomplete event from the GUI in the JSON editor.
    let mut currently_edited_event: Signal<Event> = use_signal(|| event_to_edit.clone());
    let event_from_json_editor: Signal<Option<Event>> = use_signal(|| None);
    let mut show_json_editor = use_signal(|| false);

    let mut new_event_type = use_signal(|| event_to_edit.event_type.clone());
    let mut new_event_target = use_signal(|| event_to_edit.event_target_id);
    let mut clock_event_frequency = use_signal(|| event_to_edit.clock_event_frequency.clone());
    let clock_event_first_trigger = create_clock_event_first_trigger(event_to_edit.clone());
    let mut clock_event_first_trigger_signal = use_signal(|| clock_event_first_trigger);

    let mut ds18b20_temp_event_node_name =
        use_signal(|| event_to_edit.ds18b20_temperature_event_node_name);
    let mut ds18b20_temp_event_operator = use_signal(|| {
        event_to_edit
            .ds18b20_temperature_event_operator
            .or_else(|| Some(EventOperator::default()))
    });
    let mut ds18b20_temp_event_temp_threshold =
        use_signal(|| event_to_edit.ds18b20_temperature_event_temperature_threshold);
    let initial_event_timeout = if event_to_edit.event_timeout == 0 {
        EVENT_TIMEOUT_DEFAULT
    } else {
        event_to_edit.event_timeout
    };
    let mut event_timeout = use_signal(|| Some(initial_event_timeout));
    let mut tds_value_event_operator = use_signal(|| {
        event_to_edit
            .tds_sensor_value_event_operator
            .or_else(|| Some(EventOperator::default()))
    });
    let mut tds_value_event_tds_threshold =
        use_signal(|| event_to_edit.tds_sensor_value_event_tds_threshold);

    let create_event = move || {
        let mut event = Event::default();
        event.event_type = new_event_type();

        match new_event_type() {
            EventType::ClockEvent => {
                event.clock_event_frequency = clock_event_frequency();
                if let Some(first_trigger) = clock_event_first_trigger_signal() {
                    event.clock_event_year = Some(first_trigger.year());
                    event.clock_event_month = Some(first_trigger.month());
                    event.clock_event_day = Some(first_trigger.day());
                    event.clock_event_hour = Some(first_trigger.hour());
                    event.clock_event_minute = Some(first_trigger.minute());
                    event.clock_event_second = Some(first_trigger.second());
                }
            }
            EventType::DS18B20TemperatureEvent => {
                event.event_target_id = new_event_target();
                event.ds18b20_temperature_event_node_name = ds18b20_temp_event_node_name();
                event.ds18b20_temperature_event_operator = ds18b20_temp_event_operator();
                event.ds18b20_temperature_event_temperature_threshold =
                    ds18b20_temp_event_temp_threshold();
                event.event_timeout = event_timeout().unwrap_or_default();
            }
            EventType::SimpleSensorHighEvent | EventType::SimpleSensorLowEvent => {
                event.event_target_id = new_event_target();
                event.event_timeout = event_timeout().unwrap_or_default();
            }
            EventType::TDSSensorValueEvent => {
                event.event_target_id = new_event_target();
                event.tds_sensor_value_event_operator = tds_value_event_operator();
                event.tds_sensor_value_event_tds_threshold = tds_value_event_tds_threshold();
                event.event_timeout = event_timeout().unwrap_or_default();
            }
            EventType::AndEvent | EventType::OrEvent | EventType::NotEvent => {
                event = initial_valid_event();
                event.event_type = new_event_type()
            }
        }
        event
    };

    let mut submit_event = move || {
        let event = create_event();
        currently_edited_event.set(event.clone());
        let event_errors = validate_event(&event);
        if event_errors.is_empty() {
            valid_event_signal.set(Some(event))
        } else {
            valid_event_signal.set(None);
        }
        errors_signal.set(event_errors);
    };

    // Update valid event signal on change of inputs
    use_effect(move || {
        submit_event();
    });

    // Reset initial valid event after view is rendered so it is not reused after changing the event type
    use_effect(move || {
        initial_valid_event.set(Event::default());
    });

    // Update component if JSON editor content is submitted
    use_effect(move || {
        if let Some(event) = event_from_json_editor() {
            let event_clone = event.clone();
            new_event_type.set(event.event_type);
            new_event_target.set(event.event_target_id);
            clock_event_frequency.set(event.clock_event_frequency);
            let clock_event_first_trigger = create_clock_event_first_trigger(event_clone);
            clock_event_first_trigger_signal.set(clock_event_first_trigger);
            ds18b20_temp_event_node_name.set(event.ds18b20_temperature_event_node_name);
            ds18b20_temp_event_operator.set(event.ds18b20_temperature_event_operator);
            ds18b20_temp_event_temp_threshold
                .set(event.ds18b20_temperature_event_temperature_threshold);
            tds_value_event_operator.set(event.tds_sensor_value_event_operator);
            tds_value_event_tds_threshold.set(event.tds_sensor_value_event_tds_threshold);
            event_timeout.set(Some(event.event_timeout));

            errors_signal.set(Vec::new());
            show_json_editor.set(false);
        }
    });

    rsx! {
        div { class: "bordered-container bordered-container-primary",
            if show_json_editor() {
                JsonEditor {
                    initial_value: currently_edited_event(),
                    valid_value: event_from_json_editor,
                    show_editor: show_json_editor,
                }
            } else {
                button {
                    class: "button button-small primary-button",
                    r#type: "button",
                    onclick: move |_| {
                        show_json_editor.set(true);
                    },
                    "data-testid": "button-edit-event-edit-in-json-editor",
                    {t!("EditEvent_EditInJsonEditor")}
                }
                EventTypeSelect { event_type_signal: new_event_type }
                match new_event_type() {
                    EventType::ClockEvent => rsx! {
                        ClockEventInput {
                            frequency: clock_event_frequency,
                            first_trigger: clock_event_first_trigger_signal,
                        }
                    },
                    EventType::DS18B20TemperatureEvent => rsx! {
                        DS128B20TemperatureEventInput {
                            esp_id,
                            event_target_id: new_event_target,
                            node_name: ds18b20_temp_event_node_name,
                            operator: ds18b20_temp_event_operator,
                            temperature_threshold: ds18b20_temp_event_temp_threshold,
                            timeout: event_timeout,
                            errors_signal,
                        }
                    },
                    EventType::SimpleSensorHighEvent | EventType::SimpleSensorLowEvent => {
                        rsx! {
                            SimpleSensorEventInput {
                                esp_id,
                                event_target_id: new_event_target,
                                timeout: event_timeout,
                                errors_signal,
                            }
                        }
                    }
                    EventType::TDSSensorValueEvent => {
                        rsx! {
                            TDSSensorValueEventInput {
                                esp_id,
                                event_target_id: new_event_target,
                                operator: tds_value_event_operator,
                                tds_threshold: tds_value_event_tds_threshold,
                                timeout: event_timeout,
                                errors_signal,
                            }
                        }
                    }
                    EventType::AndEvent | EventType::OrEvent | EventType::NotEvent => {
                        render_info_message(
                            t!("EditEvent_EventTypeCanOnlyBeEditedInJsonEditor").as_ref(),
                        )
                    }
                }
            }
        }
    }
}

/// Returns the [NaiveDateTime] representing the first trigger of the given clock event.
/// Returns [None] if the event is not a [ClockEvent] or contains an invalid timestamp.
fn create_clock_event_first_trigger(event: Event) -> Option<NaiveDateTime> {
    let clock_event: ClockEvent = ClockEvent::try_from(event).ok()?;
    let date = NaiveDate::from_ymd_opt(clock_event.year, clock_event.month, clock_event.day)?;
    let time = NaiveTime::from_hms_opt(clock_event.hour, clock_event.minute, clock_event.second)?;
    let datetime = NaiveDateTime::new(date, time);
    Some(datetime)
}

/// Checks if the given [Event] has valid values for all fields required by the [`Event::event_type`].
/// Returns a [Vec] containing all validation errors. If the event is valid, an empty [Vec] is returned.
fn validate_event(event: &Event) -> Vec<String> {
    let mut errors: Vec<String> = Vec::new();
    if DEVICE_SPECIFIC_EVENTS.contains(&event.event_type) {
        if event.event_target_id.is_none() {
            errors.push(
                t!(
                    "Validation_ErrorOptionMustBeSome",
                    label = t!("EditRoutine_TargetDevice")
                )
                .to_string(),
            );
        }
        if event.event_timeout < EVENT_TIMEOUT_MIN {
            errors.push(
                t!(
                    "Validation_ErrorValueMustBeGreaterThan",
                    label = t!("EditEvent_Timeout"),
                    greater = EVENT_TIMEOUT_MIN,
                )
                .to_string(),
            );
        }
    }

    match event.event_type {
        EventType::ClockEvent => {
            match event.clock_event_frequency {
                None => {
                    errors.push(
                        t!(
                            "Validation_ErrorOptionMustBeSome",
                            label = t!("EditEvent_FrequencyType")
                        )
                        .to_string(),
                    );
                }
                Some(Frequency::Custom { seconds }) => {
                    if seconds < 1 {
                        errors.push(
                            t!(
                                "Validation_ErrorValueMustBeGreaterThan",
                                label = t!("EditEvent_CustomFrequencySeconds"),
                                greater = CLOCK_EVENT_FREQUENCY_MIN,
                            )
                            .to_string(),
                        );
                    }
                }
                _ => {}
            }
            let first_trigger = create_clock_event_first_trigger(event.clone());
            if first_trigger.is_none() {
                errors.push(
                    t!(
                        "Validation_ErrorOptionMustBeSome",
                        label = t!("EditEvent_ClockEventFirstTrigger")
                    )
                    .to_string(),
                );
            }
        }
        EventType::DS18B20TemperatureEvent => {
            if event.ds18b20_temperature_event_node_name.is_none() {
                errors.push(
                    t!(
                        "Validation_ErrorOptionMustBeSome",
                        label = t!("EditRoutine_DS18B20Node")
                    )
                    .to_string(),
                );
            }
            if event.ds18b20_temperature_event_operator.is_none() {
                errors.push(
                    t!(
                        "Validation_ErrorOptionMustBeSome",
                        label = t!("EditEvent_EventOperator")
                    )
                    .to_string(),
                );
            }
            match event.ds18b20_temperature_event_temperature_threshold {
                Some(threshold) => {
                    if !(DS18B20_TEMPERATURE_THRESHOLD_MIN..=DS18B20_TEMPERATURE_THRESHOLD_MAX)
                        .contains(&threshold)
                    {
                        errors.push(
                            t!(
                                "Validation_ErrorValueMustBeLessThanAndGreaterThan",
                                label = t!("EditEvent_TemperatureThreshold"),
                                less = DS18B20_TEMPERATURE_THRESHOLD_MIN,
                                greater = DS18B20_TEMPERATURE_THRESHOLD_MAX,
                            )
                            .to_string(),
                        );
                    }
                }
                None => {
                    errors.push(
                        t!(
                            "Validation_ErrorOptionMustBeSome",
                            label = t!("EditEvent_TemperatureThreshold")
                        )
                        .to_string(),
                    );
                }
            }
        }
        EventType::SimpleSensorHighEvent | EventType::SimpleSensorLowEvent => {}
        EventType::TDSSensorValueEvent => {
            if event.tds_sensor_value_event_operator.is_none() {
                errors.push(
                    t!(
                        "Validation_ErrorOptionMustBeSome",
                        label = t!("EditEvent_EventOperator")
                    )
                    .to_string(),
                );
            }
            if event.tds_sensor_value_event_tds_threshold.is_none() {
                errors.push(
                    t!(
                        "Validation_ErrorOptionMustBeSome",
                        label = t!("EditEvent_TdsThreshold")
                    )
                    .to_string(),
                );
            }
        }
        EventType::AndEvent | EventType::OrEvent | EventType::NotEvent => {
            let conversion_error = get_event_conversion_error(event.clone());
            if let Some(error) = conversion_error {
                errors.push(error.to_string());
            }
        }
    }
    errors
}

/// Try to convert the given event to its specific event type. If the conversion fails, the respective error is returned.
fn get_event_conversion_error(event: Event) -> Option<APIError> {
    match event.event_type {
        EventType::AndEvent => AndEvent::try_from(event).err(),
        EventType::OrEvent => OrEvent::try_from(event).err(),
        EventType::NotEvent => NotEvent::try_from(event).err(),
        EventType::ClockEvent => ClockEvent::try_from(event).err(),
        EventType::SimpleSensorHighEvent => SimpleSensorHighEvent::try_from(event).err(),
        EventType::SimpleSensorLowEvent => SimpleSensorLowEvent::try_from(event).err(),
        EventType::DS18B20TemperatureEvent => DS18B20TemperatureEvent::try_from(event).err(),
        EventType::TDSSensorValueEvent => TDSSensorValueEvent::try_from(event).err(),
    }
}

/// Render a select which allows selecting an [EventType].
#[component]
fn EventTypeSelect(event_type_signal: Signal<EventType>) -> Element {
    let initially_selected_type = event_type_signal();

    rsx! {
        label { class: "input-label", {t!("EditEvent_EventType")} }
        select {
            onchange: move |event| {
                let selected_type = event.parsed::<EventType>().unwrap_or_default();
                event_type_signal.set(selected_type);
            },
            "data-testid": "select-event-type",
            {
                let mut event_types_sorted: Vec<EventType> = EventType::iter().collect();
                event_types_sorted.sort_by_key(|event_type| event_type.to_string());
                event_types_sorted
                    .into_iter()
                    .map(|event_type| {
                        let type_identifier = event_type.to_string();
                        let type_label = get_event_type_label(&event_type);
                        rsx! {
                            option {
                                key: "{event_type}",
                                value: "{event_type}",
                                initial_selected: "{initially_selected_type == event_type}",
                                "data-testid": "option-event-type-".to_owned() + &type_identifier,
                                "{type_label}"
                            }
                        }
                    })
            }
        }
    }
}

fn get_event_type_label(event_type: &EventType) -> String {
    match event_type {
        EventType::AndEvent => t!("EditEvent_AndEvent").to_string(),
        EventType::OrEvent => t!("EditEvent_OrEvent").to_string(),
        EventType::NotEvent => t!("EditEvent_NotEvent").to_string(),
        EventType::ClockEvent => t!("EditEvent_ClockEvent").to_string(),
        EventType::SimpleSensorHighEvent => t!("EditEvent_SimpleSensorHighEvent").to_string(),
        EventType::SimpleSensorLowEvent => t!("EditEvent_SimpleSensorLowEvent").to_string(),
        EventType::DS18B20TemperatureEvent => t!("EditEvent_Ds118b20TemperatureEvent").to_string(),
        EventType::TDSSensorValueEvent => t!("EditEvent_TdsSensorValueEvent").to_string(),
    }
}

/// Render input fields specific to [EventType::ClockEvent].
#[component]
fn ClockEventInput(
    frequency: Signal<Option<Frequency>>,
    first_trigger: Signal<Option<NaiveDateTime>>,
) -> Element {
    rsx! {
        FrequencySelect { frequency }
        DateTimePicker {
            label: t!("EditEvent_ClockEventFirstTrigger").to_string(),
            date_time_utc: first_trigger,
        }
    }
}

/// Render a select which allows selecting a [Frequency].
/// * `frequency` [Signal] which contains the initial frequency. It is also used to retrieve the newly selected one. Contains [None] if no valid frequency is selected.
#[component]
fn FrequencySelect(frequency: Signal<Option<Frequency>>) -> Element {
    let initially_selected_frequency = frequency().unwrap_or_default();
    // Set initial frequency. Needed if initial signal value is None and default frequency is used.
    use_effect({
        let initial_frequency_clone = initially_selected_frequency.clone();
        move || frequency.set(Some(initial_frequency_clone.clone()))
    });

    let initial_custom_seconds = match initially_selected_frequency {
        Frequency::Custom { seconds } => Some(seconds),
        _ => None,
    };
    let custom_seconds = use_signal(|| initial_custom_seconds);
    let custom_seconds_input_params = ValidatedNumberInputParameters::new(
        t!("EditEvent_CustomFrequencySeconds").to_string(),
        custom_seconds,
    )
    .min(CLOCK_EVENT_FREQUENCY_MIN)
    .clone();

    // Update custom frequency value
    use_effect(move || {
        let current_frequency = frequency.peek().clone().unwrap_or_default();
        let current_custom_seconds = custom_seconds();
        if let Frequency::Custom { .. } = current_frequency {
            match current_custom_seconds {
                Some(seconds) => frequency.set(Some(Frequency::Custom { seconds })),
                None => frequency.set(None),
            }
        }
    });

    use_effect(move || {
        dioxus::logger::tracing::info!("{:?}", frequency());
    });

    rsx! {
        label { class: "input-label", {t!("EditEvent_FrequencyType")} }
        select {
            onchange: move |event| {
                let selected_frequency = event.parsed::<Frequency>().unwrap_or_default();
                frequency.set(Some(selected_frequency));
            },
            "data-testid": "select-frequency",
            {
                Frequency::iter()
                    .map(|frequency| {
                        let frequency_identifier = frequency.to_string();
                        let frequency_label = get_frequency_label(&frequency);
                        rsx! {
                            option {
                                key: "{frequency}",
                                value: "{frequency}",
                                initial_selected: "{initially_selected_frequency == frequency}",
                                "data-testid": "option-frequency-".to_owned() + &frequency_identifier,
                                "{frequency_label}"
                            }
                        }
                    })
            }
        }
        if let Frequency::Custom { .. } = frequency().unwrap_or_default() {
            ValidatedNumberInput { parameters: custom_seconds_input_params }
        }
    }
}

fn get_frequency_label(frequency: &Frequency) -> String {
    match frequency {
        Frequency::Hourly => t!("EditEvent_FrequencyHourly").to_string(),
        Frequency::Daily => t!("EditEvent_FrequencyDaily").to_string(),
        Frequency::Monthly => t!("EditEvent_FrequencyMonthly").to_string(),
        Frequency::Yearly => t!("EditEvent_FrequencyYearly").to_string(),
        Frequency::Custom { seconds: _seconds } => t!("EditEvent_FrequencyCustom").to_string(),
    }
}

/// Render an input which allows picking a date and time.
/// The picker shows the selected time in the local timezone of the user. Values of the `date_time_utc` signal are always in UTC.
/// * `label` Label used for the picker.
/// * `date_time_utc` [Signal] which contains the initial timestamp. It is also used to retrieve the newly selected one. Always contains time in UTC. Contains [None] if no valid timestamp is set.
#[component]
fn DateTimePicker(label: String, date_time_utc: Signal<Option<NaiveDateTime>>) -> Element {
    let local_offset_to_utc = chrono::Local::now().offset().local_minus_utc();
    let timezone_offset_duration = Duration::seconds(local_offset_to_utc.into());

    let initial_local_datetime = date_time_utc()
        .map(|datetime| datetime + timezone_offset_duration)
        .unwrap_or(Local::now().naive_local());
    let initial_local_datetime_string = initial_local_datetime.format(DATETIME_FORMAT).to_string();
    let mut datetime_string = use_signal(|| initial_local_datetime_string);

    use_effect(move || {
        let initial_utc_datetime = initial_local_datetime - timezone_offset_duration;
        if date_time_utc.peek().clone().is_none() {
            date_time_utc.set(Some(initial_utc_datetime));
        }
    });

    use_effect(move || dioxus::logger::tracing::info!("{:?}", date_time_utc()));

    rsx! {
        label { class: "input-label", {label} }
        input {
            r#type: "datetime-local",
            value: datetime_string,
            onchange: move |event| {
                let new_datetime_string = event.value();
                datetime_string.set(new_datetime_string.clone());
                dioxus::logger::tracing::info!("{:?}", new_datetime_string.clone());
                match NaiveDateTime::parse_from_str(&new_datetime_string, DATETIME_FORMAT) {
                    Ok(local_datetime) => {
                        let utc_datetime = local_datetime - timezone_offset_duration;
                        date_time_utc.set(Some(utc_datetime));
                    }
                    Err(_) => date_time_utc.set(None),
                }
            },
            "data-testid": "input-datetime",
        }
    }
}

/// Render input fields specific to [EventType::DS18B20TemperatureEvent].
#[component]
fn DS128B20TemperatureEventInput(
    esp_id: String,
    event_target_id: Signal<Option<u16>>,
    node_name: Signal<Option<String>>,
    operator: Signal<Option<EventOperator>>,
    temperature_threshold: Signal<Option<DegreesCelsius>>,
    timeout: Signal<Option<Second>>,
    errors_signal: Signal<Vec<String>>,
) -> Element {
    let temperature_threshold_input_params = ValidatedNumberInputParameters::new(
        t!("EditEvent_TemperatureThreshold").to_string(),
        temperature_threshold,
    )
    .min(DS18B20_TEMPERATURE_THRESHOLD_MIN)
    .max(DS18B20_TEMPERATURE_THRESHOLD_MAX)
    .data_testid("input-ds18b20-temperature-event-temperature-threshold")
    .clone();

    let aquarium_hint_params = AquariumHintParameters::new(&esp_id)
        .with_temperatures()
        .clone();

    rsx! {
        TargetDeviceSelect {
            esp_id: esp_id.clone(),
            device_type: DeviceType::DS18B20Master,
            selected_device_id: event_target_id,
            errors_signal,
            label: t!("EditRoutine_TargetDevice").to_string(),
        }
        DS18B20NodeSelect {
            esp_id: esp_id.clone(),
            device_id: event_target_id(),
            selected_node: node_name,
        }
        EventOperatorSelect { event_operator_signal: operator }
        AquariumHints { parameters: aquarium_hint_params }
        ValidatedNumberInput { parameters: temperature_threshold_input_params }
        TimeoutInput { timeout }
    }
}

/// Render a select which allows selecting an [EventOperator].
#[component]
fn EventOperatorSelect(event_operator_signal: Signal<Option<EventOperator>>) -> Element {
    let initially_selected_operator = event_operator_signal().unwrap_or_default();

    rsx! {
        label { class: "input-label", {t!("EditEvent_EventOperator")} }
        select {
            onchange: move |event| {
                let selected_operator = event.parsed::<EventOperator>().unwrap_or_default();
                event_operator_signal.set(Some(selected_operator));
            },
            "data-testid": "select-event-operator",
            {
                EventOperator::iter()
                    .map(|operator| {
                        let operator_identifier = operator.to_string();
                        let operator_label = get_event_operator_label(&operator);
                        rsx! {
                            option {
                                key: "{operator}",
                                value: "{operator}",
                                initial_selected: "{initially_selected_operator == operator}",
                                "data-testid": "option-event-operator-".to_owned() + &operator_identifier,
                                "{operator_label}"
                            }
                        }
                    })
            }
        }
    }
}

fn get_event_operator_label(event_operator: &EventOperator) -> String {
    match event_operator {
        EventOperator::LessThan => t!("EditEvent_LessThan").to_string(),
        EventOperator::GreaterThan => t!("EditEvent_GreaterThan").to_string(),
    }
}

/// Render an input field for specifying the [`Event::event_timeout`].
#[component]
fn TimeoutInput(timeout: Signal<Option<Second>>) -> Element {
    let timeout_input_params =
        ValidatedNumberInputParameters::new(t!("EditEvent_Timeout").to_string(), timeout)
            .min(EVENT_TIMEOUT_MIN)
            .data_testid("input-event-timeout")
            .clone();

    rsx! {
        ValidatedNumberInput { parameters: timeout_input_params }
    }
}

/// Render input fields specific to [EventType::SimpleSensorHighEvent] and [EventType::SimpleSensorLowEvent].
#[component]
fn SimpleSensorEventInput(
    esp_id: String,
    event_target_id: Signal<Option<u16>>,
    timeout: Signal<Option<Second>>,
    errors_signal: Signal<Vec<String>>,
) -> Element {
    rsx! {
        TargetDeviceSelect {
            esp_id: esp_id.clone(),
            device_type: DeviceType::SimpleSensor,
            selected_device_id: event_target_id,
            errors_signal,
            label: t!("EditRoutine_TargetDevice").to_string(),
        }
        TimeoutInput { timeout }
    }
}

/// Render input fields specific to [EventType::TDSSensorValueEvent].
#[component]
fn TDSSensorValueEventInput(
    esp_id: String,
    event_target_id: Signal<Option<u16>>,
    operator: Signal<Option<EventOperator>>,
    tds_threshold: Signal<Option<PartsPerMillion>>,
    timeout: Signal<Option<Second>>,
    errors_signal: Signal<Vec<String>>,
) -> Element {
    let tds_threshold_input_params = ValidatedNumberInputParameters::new(
        t!("EditEvent_TdsThreshold").to_string(),
        tds_threshold,
    )
    .min(TDS_THRESHOLD_MIN)
    .data_testid("input-tds-value-event-tds-threshold")
    .clone();

    rsx! {
        TargetDeviceSelect {
            esp_id: esp_id.clone(),
            device_type: DeviceType::TDSSensor,
            selected_device_id: event_target_id,
            errors_signal,
            label: t!("EditRoutine_TargetDevice").to_string(),
        }
        EventOperatorSelect { event_operator_signal: operator }
        ValidatedNumberInput { parameters: tds_threshold_input_params }
        TimeoutInput { timeout }
    }
}
