use dioxus::prelude::*;

#[component]
pub fn FeedbackBanner(tone: String, message: String) -> Element {
    let class = format!("feedback-banner {tone}");
    rsx! {
        div { class: class,
            p { class: "feedback-banner-text zh", "{message}" }
        }
    }
}
