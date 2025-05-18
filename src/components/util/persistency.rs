use crate::backend::persistency::esp::{get_esp, get_existing_esps, Esp};
use dioxus::prelude::*;
use dioxus::signals::Signal;
use rust_i18n::t;

/// Render a select containing all saved [Esp] instances.
/// * `selected_esp` - [Signal] containing the selected [Esp] or [None] if none is selected.
#[component]
pub fn EspSelect(selected_esp: Signal<Option<Esp>>) -> Element {
    let esps = get_existing_esps().esps;
    rsx! {
        label { class: "input-label", {t!("Persistency_LabelDevice")} }
        select {
            onchange: move |event| {
                let selected_id = event.value();
                let esp = get_esp(&selected_id);
                selected_esp.set(esp);
            },
            option { value: "", {t!("Persistency_LabelSelectDevice")} }
            {esps.iter().map(|(id, esp)| rsx! {
                option { key: "{id}", value: "{id}", "{esp.ip}" }
            })}
        }
    }
}
