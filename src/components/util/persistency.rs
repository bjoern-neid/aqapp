//! This module contains functions used to render reusable UI components which allow interaction with the persistent storage signals.

use crate::backend::persistency::aquarium::{get_aquarium, get_existing_aquariums, Aquarium};
use crate::backend::persistency::esp::{
    get_aquarium_mapped_to_esp, get_esp, get_esps_from_context, get_existing_esps, Esp,
};
use dioxus::prelude::*;
use dioxus::signals::Signal;
use rust_i18n::t;
use serde_json::to_string;

/// Render a select containing all saved [Esp] instances.
/// * `selected_esp` - [Signal] containing the selected [Esp] or [None] if none is selected.
#[component]
pub fn EspSelect(selected_esp: Signal<Option<Esp>>) -> Element {
    let esps_signal = get_esps_from_context();
    let esps = get_existing_esps(esps_signal);
    let initially_selected_id = selected_esp()
        .map(|esp| esp.id)
        .unwrap_or("default".to_string());
    rsx! {
        label { class: "input-label", {t!("Persistency_LabelDevice")} }
        select {
            "data-testid": "select-esp",
            onchange: move |event| {
                let selected_id = event.value();
                let esp = get_esp(&selected_id, esps_signal);
                selected_esp.set(esp);
            },
            option { value: "", {t!("Persistency_LabelSelectDevice")} }
            {
                esps.iter()
                    .map(|(id, esp)| {
                        let name = esp.name.clone().unwrap_or_default();
                        let ip = esp.ip;
                        let esp_label = format!("{name} ({ip})");
                        rsx! {
                            option {
                                key: "{id}",
                                value: "{id}",
                                initial_selected: "{initially_selected_id == *id}",
                                "{esp_label}"
                            }
                        }
                    })
            }
        }
    }
}

/// Render a select containing all saved [Aquarium] instances.
/// * `selected_aquarium` - [Signal] containing the selected [Aquarium] or [None] if none is selected.
#[component]
pub fn AquariumSelect(selected_aquarium: Signal<Option<Aquarium>>) -> Element {
    let aquariums = get_existing_aquariums().aquariums;
    let initially_selected_id = selected_aquarium()
        .map(|aq| aq.id)
        .unwrap_or("default".to_string());

    rsx! {
        label { class: "input-label", {t!("Persistency_LabelAssignToAquarium")} }
        select {
            onchange: move |event| {
                let selected_id = event.value();
                let aquarium = get_aquarium(&selected_id);
                selected_aquarium.set(aquarium);
            },
            "data-testid": "select-aquarium",
            option { value: "default", {t!("Persistency_LabelSelectAquarium")} }
            {aquariums.iter().map(|(id, aquarium)| rsx! {
                option {
                    key: "{id}",
                    value: "{id}",
                    initial_selected: "{initially_selected_id == *id}",
                    "{aquarium.name}"
                }
            })}
        }
    }
}

#[derive(Clone, PartialEq)]
pub struct AquariumHintParameters {
    esp_id: String,
    show_volume: bool,
    show_temperatures: bool,
}

impl AquariumHintParameters {
    /// Creates new parameters to show aquarium hints for the aquarium assigned to the given ESP
    pub fn new(esp_id: &str) -> Self {
        Self {
            esp_id: esp_id.to_string(),
            show_volume: false,
            show_temperatures: false,
        }
    }

    // Show a hint with the aquarium's volume
    pub fn with_volume(&mut self) -> &mut Self {
        self.show_volume = true;
        self
    }

    // Show a hint with the aquarium's minimum and maximum temperature
    pub fn with_temperatures(&mut self) -> &mut Self {
        self.show_temperatures = true;
        self
    }
}

/// Renders a text containing a description of the ESP's aquarium attributes.
/// If there is no aquarium assigned to the ESP, nothing is rendered.
/// * `parameters` - Parameters containing the ESP id and which attributes to show.
#[component]
pub fn AquariumHints(parameters: AquariumHintParameters) -> Element {
    let assigned_aquarium_option = get_aquarium_mapped_to_esp(&parameters.esp_id);
    if assigned_aquarium_option.is_none() {
        return rsx! {};
    }

    let assigned_aquarium = assigned_aquarium_option.unwrap();
    let mut hints = t!("Persistency_AquariumAttributes").to_string();
    if parameters.show_volume {
        append_hint_line(
            &mut hints,
            t!("EditAquarium_VolumeLiters").to_string(),
            assigned_aquarium.volume_liters,
        );
    }
    if parameters.show_temperatures {
        append_hint_line(
            &mut hints,
            t!("EditAquarium_MinTemperature").to_string(),
            assigned_aquarium.min_temp_c,
        );
        append_hint_line(
            &mut hints,
            t!("EditAquarium_MaxTemperature").to_string(),
            assigned_aquarium.max_temp_c,
        );
    }
    rsx! {
        span { class: "show-line-breaks", {hints} }
    }
}

fn append_hint_line<T: ToString>(hint_string: &mut String, hint_label: String, value: T) {
    let value_string = value.to_string();
    let hint_line = format!("{hint_label}: {value_string}\n");
    hint_string.push_str(&hint_line);
}
