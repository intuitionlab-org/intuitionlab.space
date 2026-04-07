use crate::components::ServiceStatusChip;
use crate::route::Route;
use dioxus::prelude::*;

#[component]
pub fn ServicePulseCard(
    title: String,
    status: String,
    status_tone: String,
    metric_label: String,
    metric_value: String,
    note: String,
    to: Route,
) -> Element {
    rsx! {
        Link {
            to: to.clone(),
            class: "pulse-card",
            div { class: "pulse-card-head",
                p { class: "pulse-card-title", "{title}" }
                ServiceStatusChip { status: status, tone: status_tone }
            }
            div { class: "pulse-card-metric",
                p { class: "pulse-card-label", "{metric_label}" }
                p { class: "pulse-card-value", "{metric_value}" }
            }
            p { class: "pulse-card-note zh", "{note}" }
        }
    }
}
