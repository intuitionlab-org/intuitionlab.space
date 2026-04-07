use crate::route::Route;
use dioxus::prelude::*;

#[component]
pub fn ActionTile(
    eyebrow: String,
    title: String,
    desc: String,
    meta: String,
    to: Route,
) -> Element {
    rsx! {
        Link {
            to: to.clone(),
            class: "action-tile",
            div { class: "action-tile-head",
                p { class: "action-tile-eyebrow", "{eyebrow}" }
                span { class: "action-tile-arrow", "→" }
            }
            h3 { class: "action-tile-title zh", "{title}" }
            p { class: "action-tile-desc zh", "{desc}" }
            p { class: "action-tile-meta zh", "{meta}" }
        }
    }
}
