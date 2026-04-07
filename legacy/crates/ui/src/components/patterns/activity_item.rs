use crate::route::Route;
use dioxus::prelude::*;

#[component]
pub fn ActivityItem(
    eyebrow: String,
    title: String,
    detail: String,
    meta: String,
    to: Route,
) -> Element {
    rsx! {
        Link {
            to: to.clone(),
            class: "activity-item",
            div { class: "activity-item-head",
                p { class: "activity-item-eyebrow", "{eyebrow}" }
                p { class: "activity-item-meta", "{meta}" }
            }
            h3 { class: "activity-item-title zh", "{title}" }
            p { class: "activity-item-detail zh", "{detail}" }
        }
    }
}
