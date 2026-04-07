use super::InsightRow;
use dioxus::prelude::*;

#[component]
pub fn InsightsPage() -> Element {
    let items = use_loader(move || intuitionlab_api::list_insights())?;
    let list = items.read().clone();
    rsx! {
        div { class: "page-wrap py-16",
            p { class: "font-mono text-10 tracking-wide uppercase text-ink-faint mb-4", "洞察" }
            h1 { class: "page-title zh mb-16",
                "技术思考与行业观察。"
                br {}
                span { class: "text-ink-tertiary", "不定期更新。" }
            }
            div { class: "border-t border-line",
                for insight in list.iter() {
                    InsightRow {
                        title: insight.title.clone(),
                        date: insight.date.clone(),
                        id: insight.id.clone(),
                    }
                }
            }
            if list.is_empty() {
                p { class: "text-14 text-ink-tertiary pt-6 zh", "暂无洞察，敬请期待。" }
            }
        }
    }
}
