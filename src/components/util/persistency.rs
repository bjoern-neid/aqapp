//! This module contains functions used to render reusable UI components which allow interaction with the persistent storage signals.

use crate::backend::persistency::aquarium::{get_aquarium, get_existing_aquariums, Aquarium};
use crate::backend::persistency::esp::{get_esp, get_esps_from_context, get_existing_esps, Esp};
use dioxus::prelude::*;
use dioxus::signals::Signal;
use rust_i18n::t;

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
