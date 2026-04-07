use dioxus::prelude::*;

#[component]
pub fn MetricCard(label: String, value: String, note: String) -> Element {
    rsx! {
        div { class: "metric-card",
            p { class: "font-mono text-10 tracking-wide uppercase text-ink-faint mb-3", "{label}" }
            p { class: "text-24 text-ink font-light mb-2", "{value}" }
            p { class: "text-12 text-ink-tertiary zh", "{note}" }
        }
    }
}
