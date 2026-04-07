use crate::components::{GuidancePanel, WorkspaceHero};
use crate::features::ddp::system::components::{DdpResourceList, DdpStatsGrid};
use crate::features::ddp::system::shell::DdpConsoleShell;
use crate::features::ddp::system::state::{use_ddp_events, use_ddp_incidents, use_ddp_resources};
use crate::route::Route;
use dioxus::prelude::*;
use std::collections::HashSet;

#[component]
pub fn DdpConsoleOverviewPage() -> Element {
    let resources = use_ddp_resources()?;
    let events = use_ddp_events()?;
    let incidents = use_ddp_incidents()?;
    let item_list = resources.read().clone();
    let event_list = events.read().clone();
    let incident_list = incidents.read().clone();
    let latest_slug = item_list
        .last()
        .map(|r| r.entry_slug.clone())
        .unwrap_or_else(|| "-".to_string());
    let protocol_count = item_list
        .iter()
        .map(|resource| resource.protocol.clone())
        .collect::<HashSet<_>>()
        .len();
    let zone_count = item_list
        .iter()
        .map(|resource| resource.deployment_zone.clone())
        .collect::<HashSet<_>>()
        .len();
    let active_count = item_list
        .iter()
        .filter(|resource| resource.status == "active")
        .count();
    let open_event_count = event_list
        .iter()
        .filter(|event| event.status == "open")
        .count();
    let triaging_incident_count = incident_list
        .iter()
        .filter(|incident| incident.status == "triaging")
        .count();
    let hero_title = if item_list.is_empty() {
        "先建立第一批 DDP 资源".to_string()
    } else if item_list.len() == 1 {
        "DDP 已有起点，接下来扩展资源表面".to_string()
    } else {
        "DDP 资源池已经开始成形".to_string()
    };
    let hero_summary = if item_list.is_empty() {
        "当前最重要的是先把第一批资源对象定义出来，包括协议、接入标识和响应画像。资源池成形之后，后续流量和分析页面才有明确落点。".to_string()
    } else {
        format!(
            "当前已登记 {} 条资源，覆盖 {} 种协议、{} 个部署区域，其中 {} 条处于 Active，另有 {} 条事件处于 Open、{} 条处置项处于 Triaging。下一步应继续提高资源组织的清晰度，而不是只堆数量。",
            item_list.len(),
            protocol_count,
            zone_count,
            active_count,
            open_event_count,
            triaging_incident_count
        )
    };
    let hero_facts = vec![
        format!("最近接入标识：`{latest_slug}`"),
        format!("协议类型数：{protocol_count}"),
        format!("部署区域数：{zone_count}"),
        format!("Active 资源：{active_count}"),
        format!("Open 事件：{open_event_count}"),
        format!("Triaging 处置项：{triaging_incident_count}"),
    ];
    let guidance_items = vec![
        "先把资源对象的命名、协议和响应画像约定清楚，再继续扩展分析页。".to_string(),
        "接入标识应直接表达资源表面的用途，不要用临时调试名。".to_string(),
        "资源池先求清晰可维护，再去追求覆盖面和复杂度。".to_string(),
    ];

    rsx! {
        DdpConsoleShell {
            title: "欺骗防御平台总览".to_string(),
            summary: "从资源、流量与分析三个方向观察服务体系，后续可以在同一子系统中逐步长成完整控制台。".to_string(),
            active: "overview".to_string(),
            div { class: "service-workspace-grid",
                WorkspaceHero {
                    eyebrow: "DDP Workspace".to_string(),
                    title: hero_title,
                    summary: hero_summary,
                    facts: hero_facts,
                    primary_label: "进入资源页".to_string(),
                    primary_to: Route::ConsoleDdpResources {},
                    secondary_label: "回到平台控制台".to_string(),
                    secondary_to: Route::ConsoleHome {},
                }
                GuidancePanel {
                    eyebrow: "推进清单".to_string(),
                    title: "把资源骨架整理成可扩展子系统".to_string(),
                    items: guidance_items,
                    action_label: "继续登记资源 →".to_string(),
                    action_to: Route::ConsoleDdpResources {},
                }
            }

            div { class: "service-workspace-grid mt-12",
                section { class: "surface-panel",
                    h2 { class: "font-mono text-12 tracking-wide uppercase text-ink-secondary mb-6", "结构摘要" }
                    DdpStatsGrid {
                        total: item_list.len(),
                        latest_slug: latest_slug,
                        protocol_count: protocol_count,
                        zone_count: zone_count,
                        active_count: active_count,
                    }
                }

                section { class: "surface-panel",
                    h2 { class: "font-mono text-12 tracking-wide uppercase text-ink-secondary mb-6", "资源组织建议" }
                    div { class: "space-y-4 text-13 text-ink-secondary zh",
                        p { "1. 同一协议下的资源应尽量保持统一命名方式，避免后续分析时难以聚合。" }
                        p { "2. 响应画像代表交互风格，不应和资源名称混成一层语义。" }
                        p { "3. 资源形成规模后，应继续把交互事件和处理状态接进控制台，而不是只停在资源层。" }
                    }
                }
            }

            section { class: "mt-12",
                div { class: "flex items-baseline justify-between mb-6",
                    h2 { class: "font-mono text-12 tracking-wide uppercase text-ink-secondary", "最近资源" }
                    Link {
                        to: Route::ConsoleDdpResources {},
                        class: "text-12 text-ink-tertiary hover:text-ink-secondary zh",
                        "查看全部 →"
                    }
                }
                DdpResourceList {
                    items: item_list.iter().rev().take(3).cloned().collect(),
                    empty_message: "当前还没有欺骗资源。先去资源页创建第一条配置。".to_string(),
                }
            }
        }
    }
}
