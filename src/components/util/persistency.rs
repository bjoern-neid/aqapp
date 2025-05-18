use crate::backend::persistency::esp::{get_esp, get_existing_esps, Esp};
use dioxus::prelude::*;
use dioxus::signals::Signal;
use rust_i18n::t;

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
