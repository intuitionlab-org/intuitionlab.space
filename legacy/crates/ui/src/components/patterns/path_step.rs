use dioxus::prelude::*;

#[component]
pub fn PathStep(index: String, title: String, body: String) -> Element {
    rsx! {
        article { class: "path-step",
            div { class: "path-step-head",
                span { class: "path-step-index", "{index}" }
                h3 { class: "path-step-title zh", "{title}" }
            }
            p { class: "path-step-body zh", "{body}" }
        }
    }
}
