use crate::components::error_handling::render_error_view;
use dioxus::prelude::*;
use rust_i18n::t;

/// Renders a view showing an error if the current route can not be found
#[component]
pub fn PageNotFound(segments: Vec<String>) -> Element {
    rsx! {
        {render_error_view(t!("PageNotFound_NotFound").to_string())}
    }
}
