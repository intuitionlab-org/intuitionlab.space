use dioxus::prelude::*;

#[component]
pub fn ServiceStatusChip(status: String, tone: String) -> Element {
    let status_class = format!("service-chip {}", tone);

    rsx! {
        span { class: status_class, "{status}" }
    }
}
