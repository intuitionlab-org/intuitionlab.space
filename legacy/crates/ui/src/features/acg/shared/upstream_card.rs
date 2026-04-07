use crate::components::FactChip;
use dioxus::prelude::*;

#[component]
pub fn AcgUpstreamTargetCard(upstream: intuitionlab_api::AcgUpstreamTargetDto) -> Element {
    let upstream_host = upstream
        .base_url
        .trim()
        .trim_start_matches("https://")
        .trim_start_matches("http://")
        .split('/')
        .next()
        .unwrap_or(&upstream.base_url)
        .to_string();

    rsx! {
        div { class: "object-card",
            div { class: "flex items-baseline justify-between gap-4 flex-wrap",
                h3 { class: "text-16 font-medium text-ink zh", "{upstream.name}" }
                span { class: "font-mono text-11 text-ink-faint", "{upstream.created_at}" }
            }
            p { class: "mt-2 text-13 text-ink-secondary break-all", "目标地址：{upstream.base_url}" }
            div { class: "object-card-facts",
                FactChip { label: "slug".to_string(), value: upstream.slug.clone() }
                FactChip { label: "zone".to_string(), value: upstream.zone.clone() }
                FactChip { label: "host".to_string(), value: upstream_host }
            }
        }
    }
}
