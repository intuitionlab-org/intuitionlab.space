use crate::features::insights::{InsightDetailPage, InsightsPage};
use dioxus::prelude::*;

#[component]
pub fn Insights() -> Element {
    rsx! { InsightsPage {} }
}

#[component]
pub fn Insight(id: String) -> Element {
    rsx! { InsightDetailPage { id: id } }
}
