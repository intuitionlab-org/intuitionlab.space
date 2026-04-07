use crate::components::FactChip;
use dioxus::prelude::*;

#[component]
pub fn AcgConfigCard(config: intuitionlab_api::AcgConfigDto) -> Element {
    let path_mode = match config.path_mode.as_str() {
        "strip_prefix" => "剥离前缀",
        "keep_prefix" => "保留前缀",
        _ => config.path_mode.as_str(),
    };
    let upstream_host = config
        .upstream_base_url
        .trim()
        .trim_start_matches("https://")
        .trim_start_matches("http://")
        .split('/')
        .next()
        .unwrap_or(&config.upstream_base_url)
        .to_string();
    let certificate_ref = config
        .certificate_ref
        .clone()
        .unwrap_or_else(|| "未绑定".to_string());

    rsx! {
        div { class: "object-card",
            div { class: "flex items-baseline justify-between gap-4 flex-wrap",
                h3 { class: "text-16 font-medium text-ink zh", "{config.name}" }
                span { class: "font-mono text-11 text-ink-faint", "{config.created_at}" }
            }
            p { class: "mt-2 text-13 text-ink-secondary break-all", "上游目标：{config.upstream_name} · {config.upstream_base_url}" }
            div { class: "object-card-facts",
                FactChip { label: "slug".to_string(), value: config.slug.clone() }
                FactChip { label: "entry".to_string(), value: config.host.clone() }
                FactChip { label: "upstream".to_string(), value: config.upstream_name.clone() }
                FactChip { label: "env".to_string(), value: config.environment.clone() }
                FactChip { label: "host".to_string(), value: upstream_host }
                FactChip { label: "cert".to_string(), value: certificate_ref }
                FactChip { label: "mode".to_string(), value: path_mode.to_string() }
                FactChip { label: "status".to_string(), value: config.status.clone() }
            }
        }
    }
}
