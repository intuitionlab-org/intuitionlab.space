use dioxus::prelude::*;

#[component]
pub fn FactChip(label: String, value: String) -> Element {
    rsx! {
        span { class: "fact-chip",
            span { class: "fact-chip-label", "{label}" }
            span { class: "fact-chip-value", "{value}" }
        }
    }
}
