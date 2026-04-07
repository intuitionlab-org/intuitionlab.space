use crate::components::{GuidancePanel, WorkspaceHero};
use crate::features::acg::system::components::{AcgConfigList, AcgStatsGrid};
use crate::features::acg::system::shell::AcgConsoleShell;
use crate::features::acg::system::state::{use_acg_configs, use_acg_upstream_targets};
use crate::route::Route;
use dioxus::prelude::*;
use std::collections::HashSet;

#[component]
pub fn AcgConsoleOverviewPage() -> Element {
    let acg_configs = use_acg_configs()?;
    let acg_upstreams = use_acg_upstream_targets()?;
    let config_list = acg_configs.read().clone();
    let upstream_list = acg_upstreams.read().clone();
    let latest_slug = config_list
        .last()
        .map(|g| g.slug.clone())
        .unwrap_or_else(|| "-".to_string());
    let upstream_target_count = upstream_list.len();
    let entry_hosts = config_list
        .iter()
        .map(|config| config.host.clone())
        .collect::<HashSet<_>>()
        .len();
    let environment_count = config_list
        .iter()
        .map(|config| config.environment.clone())
        .collect::<HashSet<_>>()
        .len();
    let ready_count = config_list
        .iter()
        .filter(|config| config.status == "ready")
        .count();
    let zone_count = upstream_list
        .iter()
        .map(|upstream| upstream.zone.clone())
        .collect::<HashSet<_>>()
        .len();
    let hero_title = if upstream_list.is_empty() {
        "先建立第一批上游目标".to_string()
    } else if config_list.is_empty() {
        "上游对象已就位，下一步建立入口配置".to_string()
    } else if config_list.len() == 1 {
        "ACG 已起步，接下来整理入口与目标关系".to_string()
    } else {
        "ACG 已进入对象化管理阶段".to_string()
    };
    let hero_summary = if upstream_list.is_empty() {
        "现在最重要的不是继续堆入口配置，而是先把真实业务目标建模成 upstream target。只有这样，入口、目标和交付语义才会真正分层。".to_string()
    } else {
        format!(
            "当前已登记 {} 条配置，引用 {} 个 upstream target，覆盖 {} 个入口主机、{} 个环境和 {} 个上游区域，其中 {} 条处于 Ready。下一步应继续提高对象边界的清晰度。",
            config_list.len(),
            upstream_target_count,
            entry_hosts,
            environment_count,
            zone_count,
            ready_count
        )
    };
    let hero_facts = vec![
        format!("最近接入标识：`{latest_slug}`"),
        format!("入口主机数：{entry_hosts}"),
        format!("上游目标数：{upstream_target_count}"),
        format!("上游区域数：{zone_count}"),
        format!("Ready 状态：{ready_count} 条"),
    ];
    let guidance_items = vec![
        "先建立稳定的 upstream target，再去让多个入口复用，而不是在每条配置里重复手填目标地址。"
            .to_string(),
        "生产外部入口的证书、入口主机和上游目标应作为三类不同对象边界来理解。".to_string(),
        "配置录入完成后，应把入口配置与上游对象一起交给真实应用控制网关系统消费。".to_string(),
    ];
    let primary_label = if upstream_list.is_empty() {
        "进入上游页"
    } else {
        "进入配置页"
    }
    .to_string();
    let primary_to = if upstream_list.is_empty() {
        Route::ConsoleAcgUpstreams {}
    } else {
        Route::ConsoleAcgConfigs {}
    };
    let action_label = if upstream_list.is_empty() {
        "先维护上游 →"
    } else {
        "继续维护配置 →"
    }
    .to_string();
    let action_to = if upstream_list.is_empty() {
        Route::ConsoleAcgUpstreams {}
    } else {
        Route::ConsoleAcgConfigs {}
    };

    rsx! {
        AcgConsoleShell {
            title: "应用控制网关总览".to_string(),
            summary: "先看整体对象结构，再决定是继续建立上游目标、维护入口配置，还是交付给真实网关系统使用。".to_string(),
            active: "overview".to_string(),
            div { class: "service-workspace-grid",
                WorkspaceHero {
                    eyebrow: "ACG Workspace".to_string(),
                    title: hero_title,
                    summary: hero_summary,
                    facts: hero_facts,
                    primary_label: primary_label,
                    primary_to: primary_to,
                    secondary_label: "回到平台控制台".to_string(),
                    secondary_to: Route::ConsoleHome {},
                }
                GuidancePanel {
                    eyebrow: "交付清单".to_string(),
                    title: "把 ACG 从可录入推进到可交付".to_string(),
                    items: guidance_items,
                    action_label: action_label,
                    action_to: action_to,
                }
            }

            div { class: "service-workspace-grid mt-12",
                section { class: "surface-panel",
                    h2 { class: "font-mono text-12 tracking-wide uppercase text-ink-secondary mb-6", "结构摘要" }
                    AcgStatsGrid {
                        total: config_list.len(),
                        latest_slug: latest_slug,
                        upstream_targets: upstream_target_count,
                        environment_count: environment_count,
                        ready_count: ready_count,
                    }
                }

                section { class: "surface-panel",
                    h2 { class: "font-mono text-12 tracking-wide uppercase text-ink-secondary mb-6", "命名与交接建议" }
                    div { class: "space-y-4 text-13 text-ink-secondary zh",
                        p { "1. 入口对象负责 host / certificate / release 语义，上游对象负责目标边界，不要继续混写。" }
                        p { "2. upstream target 最好直接对应稳定服务边界，而不是某个临时路径或一次性节点。" }
                        p { "3. 交付给真实网关系统前，先确认入口和上游的引用关系是否清晰且可复用。" }
                    }
                }
            }

            section { class: "mt-12",
                div { class: "flex items-baseline justify-between mb-6",
                    h2 { class: "font-mono text-12 tracking-wide uppercase text-ink-secondary", "最近配置" }
                    Link {
                        to: Route::ConsoleAcgConfigs {},
                        class: "text-12 text-ink-tertiary hover:text-ink-secondary zh",
                        "查看全部 →"
                    }
                }
                AcgConfigList {
                    items: config_list.iter().rev().take(3).cloned().collect(),
                    loading: false,
                    error: None,
                    empty_message: if upstream_list.is_empty() {
                        "当前还没有上游对象。先去上游页创建第一条 upstream target。".to_string()
                    } else {
                        "当前还没有配置。先去配置页创建第一条网关配置。".to_string()
                    },
                }
            }
        }
    }
}
