use crate::route::Route;
use dioxus::prelude::*;

#[component]
pub fn InsightDetailPage(id: String) -> Element {
    let id_clone = id.clone();
    let detail = use_loader(move || {
        let id_inner = id_clone.clone();
        async move { intuitionlab_api::get_insight(id_inner).await }
    })?;
    rsx! {
        div { class: "page-wrap py-16",
            Link {
                to: Route::Insights {},
                class: "text-12 text-ink-tertiary hover:text-ink-secondary mb-8 inline-block zh",
                "← 返回洞察"
            }
            if let Some(d) = detail.read().as_ref() {
                p { class: "font-mono text-11 text-ink-faint mb-2", "{d.date}" }
                h1 { class: "text-xl font-light text-ink zh mb-6", "{d.title}" }
                div { class: "text-14 font-light leading-[1.8] text-ink-secondary zh prose max-w-[600px]",
                    p { "{d.body}" }
                }
            } else {
                p { class: "empty-state-panel zh", "洞察不存在。" }
            }
            Link {
                to: Route::Insights {},
                class: "text-12 text-ink-tertiary hover:text-ink-secondary mt-10 inline-block zh",
                "← 返回洞察"
            }
        }
    }
}
