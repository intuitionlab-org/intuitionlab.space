use dioxus::prelude::*;

#[component]
pub fn AcgStatsGrid(
    total: usize,
    latest_slug: String,
    upstream_targets: usize,
    environment_count: usize,
    ready_count: usize,
) -> Element {
    rsx! {
        div { class: "console-stat-grid",
            AcgStatCard {
                label: "网关配置".to_string(),
                value: total.to_string(),
                note: "当前已登记的配置数量".to_string(),
            }
            AcgStatCard {
                label: "上游目标".to_string(),
                value: upstream_targets.to_string(),
                note: "当前被统一建模的 upstream target 数量".to_string(),
            }
            AcgStatCard {
                label: "最新接入标识".to_string(),
                value: latest_slug,
                note: "最近创建的一条配置".to_string(),
            }
            AcgStatCard {
                label: "环境数".to_string(),
                value: environment_count.to_string(),
                note: "当前接入治理覆盖的环境数".to_string(),
            }
            AcgStatCard {
                label: "Ready".to_string(),
                value: ready_count.to_string(),
                note: "当前已达到可交付状态的配置数量".to_string(),
            }
        }
    }
}

#[component]
fn AcgStatCard(label: String, value: String, note: String) -> Element {
    rsx! {
        div { class: "console-stat-card",
            p { class: "font-mono text-10 tracking-wide uppercase text-ink-faint mb-3", "{label}" }
            p { class: "text-24 text-ink font-light mb-2", "{value}" }
            p { class: "text-12 text-ink-tertiary zh", "{note}" }
        }
    }
}
