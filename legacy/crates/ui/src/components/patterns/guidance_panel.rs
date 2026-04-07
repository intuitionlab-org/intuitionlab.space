use crate::route::Route;
use dioxus::prelude::*;

#[component]
pub fn GuidancePanel(
    eyebrow: String,
    title: String,
    items: Vec<String>,
    action_label: String,
    action_to: Route,
) -> Element {
    rsx! {
        section { class: "guidance-panel",
            p { class: "guidance-eyebrow", "{eyebrow}" }
            h2 { class: "guidance-title zh", "{title}" }
            div { class: "guidance-list",
                for item in items.into_iter() {
                    p { class: "guidance-item zh", "{item}" }
                }
            }
            Link {
                to: action_to,
                class: "guidance-link zh",
                "{action_label}"
            }
        }
    }
}
