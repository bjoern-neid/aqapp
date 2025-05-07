use crate::Route;
use dioxus::prelude::*;
/* 
 * When the Router component is rendered, it looks for an Outlet within it. If an Outlet is present, the current route is rendered inside it. 
 * This allows us to wrap the rendered page with additional structural elements—in this case, the NavBar. 
 * This enables flexible placement and customization of the rendered content.
 */
#[component]
pub fn NavBar() -> Element {
    let router = router();

    rsx! {
        div{ 
            id: "title",

            div {
                id: "navbar-items",

                h1{
                    class: "navbar-item",
                    "AQapp"
                }

                button {
                    class: "button primary-button navbar-item",
                    onclick: move |_| {
                        if router.can_go_back() {
                            router.go_back();
                        }
                    }   ,
                    "<"
                }

                Link {
                    class: "navbar-item",
                    to: Route::MenuView, id: "home", "〽️"
                }
            }
        }
        Outlet::<Route> {}
    }
}