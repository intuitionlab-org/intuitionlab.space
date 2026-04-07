use dioxus::prelude::*;

#[component]
pub fn DdpStatsGrid(
    total: usize,
    latest_slug: String,
    protocol_count: usize,
    zone_count: usize,
    active_count: usize,
) -> Element {
    rsx! {
        div { class: "console-stat-grid",
            DdpStatCard {
                label: "资源配置".to_string(),
                value: total.to_string(),
                note: "当前已登记的欺骗资源数量".to_string(),
            }
            DdpStatCard {
                label: "协议种类".to_string(),
                value: protocol_count.to_string(),
                note: "当前资源覆盖的协议类型数".to_string(),
            }
            DdpStatCard {
                label: "最新接入标识".to_string(),
                value: latest_slug,
                note: "最近创建的一条资源".to_string(),
            }
            DdpStatCard {
                label: "部署区域".to_string(),
                value: zone_count.to_string(),
                note: "当前资源覆盖的部署上下文数".to_string(),
            }
            DdpStatCard {
                label: "Active".to_string(),
                value: active_count.to_string(),
                note: "当前处于暴露状态的资源数量".to_string(),
            }
        }
    }
}

#[component]
fn DdpStatCard(label: String, value: String, note: String) -> Element {
    rsx! {
        div { class: "console-stat-card",
            p { class: "font-mono text-10 tracking-wide uppercase text-ink-faint mb-3", "{label}" }
            p { class: "text-24 text-ink font-light mb-2", "{value}" }
            p { class: "text-12 text-ink-tertiary zh", "{note}" }
        }
    }
}
