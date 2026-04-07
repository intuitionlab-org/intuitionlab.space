use dioxus::prelude::*;

#[component]
pub fn NarrativeCard(eyebrow: String, title: String, body: String) -> Element {
    rsx! {
        article { class: "narrative-card",
            p { class: "narrative-card-eyebrow", "{eyebrow}" }
            h3 { class: "narrative-card-title zh", "{title}" }
            p { class: "narrative-card-body zh", "{body}" }
        }
    }
}
