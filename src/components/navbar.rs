use crate::Route;
use dioxus::prelude::*;
/* 
 * When the Router component is rendered, it looks for an Outlet within it. If an Outlet is present, the current route is rendered inside it. 
 * This allows us to wrap the rendered page with additional structural elements—in this case, the NavBar. 
 * This enables flexible placement and customization of the rendered content.
 */
#[component]
pub fn NavBar() -> Element {
    rsx! {
        div{ 
            id: "title",
            h1{"AQapp"}
            
            Link { to: Route::MenuView, id: "home", "〽️" }
        }
        Outlet::<Route> {}
    }
}