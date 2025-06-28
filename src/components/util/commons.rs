//! This module contains common reusable UI components.

use dioxus::prelude::*;

/// A component showing a simple checkbox.
/// * `checked` - [Signal] containing whether the box is currently checked.
/// * `label` - The label shown next to the checkbox.
#[component]
pub fn Checkbox(checked: Signal<bool>, label: String) -> Element {
    let checkbox_id = "checkbox-".to_string() + &label;
    rsx! {
        div {
            label { r#for: checkbox_id.clone(), {label} }
            input {
                id: checkbox_id,
                r#type: "checkbox",
                checked: checked(),
                onchange: move |event| {
                    let is_checked = event.parsed::<bool>().ok().unwrap();
                    checked.set(is_checked);
                },
            }
        }
    }
}
