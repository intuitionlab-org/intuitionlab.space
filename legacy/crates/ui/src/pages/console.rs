use crate::components::{ActionTile, ActivityItem, ConsoleEntryCard, MetricCard, ServicePulseCard};
use crate::features::service_catalog::platform_services;
use crate::pages::console_support::{
    console_actions, console_service_meta, recent_activity, spotlight_copy,
};
use crate::route::Route;
use dioxus::prelude::*;

#[component]
pub fn ConsoleHome() -> Element {
    let services = platform_services();
    let acg_configs = use_loader(move || intuitionlab_api::list_acg_configs())?;
    let acg_upstreams = use_loader(move || intuitionlab_api::list_acg_upstream_targets())?;
    let ddp_resources = use_loader(move || intuitionlab_api::list_ddp_resources())?;

    let acg_items = acg_configs.read().clone();
    let acg_upstream_items = acg_upstreams.read().clone();
    let ddp_items = ddp_resources.read().clone();
    let live_count = services
        .iter()
        .filter(|service| service.status == "Live")
        .count();
    let acg_primary_route = if acg_upstream_items.is_empty() {
        Route::ConsoleAcgUpstreams {}
    } else {
        Route::ConsoleAcgConfigs {}
    };
    let acg_primary_label = if acg_upstream_items.is_empty() {
        "进入 ACG 上游页"
    } else {
        "进入 ACG 配置页"
    };
    let focus = spotlight_copy(&acg_upstream_items, &acg_items, &ddp_items);
    let quick_actions = console_actions(acg_upstream_items.len(), acg_items.len(), ddp_items.len());
    let recent_activity = recent_activity(&acg_upstream_items, &acg_items, &ddp_items);
    let service_pulses = services
        .iter()
        .map(|service| {
            let (meta_label, meta_value, meta_note) =
                console_service_meta(service.id, &acg_upstream_items, &acg_items, &ddp_items);
            (
                service.title.to_string(),
                service.status.to_string(),
                service.status_tone.to_string(),
                meta_label,
                meta_value,
                meta_note,
                service.console_route.clone(),
            )
        })
        .collect::<Vec<_>>();
    let service_cards = services
        .iter()
        .map(|service| {
            let (meta_label, meta_value, meta_note) =
                console_service_meta(service.id, &acg_upstream_items, &acg_items, &ddp_items);
            (
                service.title.to_string(),
                service.status.to_string(),
                service.status_tone.to_string(),
                service.console_desc.to_string(),
                service.console_route.clone(),
                meta_label,
                meta_value,
                meta_note,
            )
        })
        .collect::<Vec<_>>();

    rsx! {
        div { class: "page-wrap py-16",
            p { class: "font-mono text-10 tracking-wide uppercase text-ink-faint mb-4", "控制台" }
            h1 { class: "page-title zh mb-8", "服务控制台平台" }
            p { class: "text-14 font-light leading-[1.8] text-ink-secondary zh max-w-[680px] mb-12",
                "这里聚合所有服务的操作面。每个服务都可以在同一仓库中维护自己的 marketing 页面与 system 子系统，并在平台层暴露统一摘要。"
            }

            div { class: "service-metrics mb-12",
                MetricCard {
                    label: "服务系统".to_string(),
                    value: services.len().to_string(),
                    note: "当前接入平台的控制台域".to_string(),
                }
                MetricCard {
                    label: "Live".to_string(),
                    value: live_count.to_string(),
                    note: "当前处于上线状态的服务".to_string(),
                }
                MetricCard {
                    label: "资源总量".to_string(),
                    value: (acg_upstream_items.len() + acg_items.len() + ddp_items.len()).to_string(),
                    note: "上游、配置与资源记录的合计数量".to_string(),
                }
            }

            section { class: "dashboard-top-grid mb-16",
                article { class: "spotlight-card",
                    p { class: "spotlight-eyebrow", "当前焦点" }
                    h2 { class: "spotlight-title zh", "{focus.title}" }
                    p { class: "spotlight-summary zh", "{focus.summary}" }
                    div { class: "spotlight-actions",
                        Link {
                            to: acg_primary_route,
                            class: "service-link-primary zh",
                            "{acg_primary_label}"
                        }
                        Link {
                            to: Route::ConsoleDdpResources {},
                            class: "service-link-secondary zh",
                            "进入 DDP 资源页"
                        }
                        Link {
                            to: Route::Services {},
                            class: "service-link-secondary zh",
                            "查看全部服务"
                        }
                    }
                    div { class: "spotlight-points",
                        for point in focus.points.iter() {
                            p { class: "spotlight-point zh", "{point}" }
                        }
                    }
                }

                aside { class: "pulse-stack",
                    for (title, status, status_tone, meta_label, meta_value, meta_note, route) in service_pulses.into_iter() {
                        ServicePulseCard {
                            title: title,
                            status: status,
                            status_tone: status_tone,
                            metric_label: meta_label,
                            metric_value: meta_value,
                            note: meta_note,
                            to: route,
                        }
                    }
                }
            }

            section { class: "service-group mb-16",
                div { class: "service-group-head mb-6",
                    h2 { class: "font-mono text-12 tracking-wide uppercase text-ink-secondary", "快捷动作" }
                    p { class: "text-13 text-ink-tertiary zh", "把最常用的入口直接放到平台首页，减少来回切换目录页。" }
                }
                div { class: "action-grid",
                    for action in quick_actions.into_iter() {
                        ActionTile {
                            eyebrow: action.eyebrow,
                            title: action.title,
                            desc: action.desc,
                            meta: action.meta,
                            to: action.to,
                        }
                    }
                }
            }

            section { class: "service-group mb-16",
                div { class: "service-group-head mb-6",
                    h2 { class: "font-mono text-12 tracking-wide uppercase text-ink-secondary", "服务工作区" }
                    p { class: "text-13 text-ink-tertiary zh", "每个服务都保留自己的 system 入口，但平台首页先把它们组织成可扫描的工作区。" }
                }
                div { class: "grid-cap",
                    for (title, status, status_tone, desc, route, meta_label, meta_value, meta_note) in service_cards.into_iter() {
                        ConsoleEntryCard {
                            title: title,
                            status: status,
                            status_tone: status_tone,
                            desc: desc,
                            meta_label: meta_label,
                            meta_value: meta_value,
                            meta_note: meta_note,
                            to: route,
                        }
                    }
                }
            }

            section { class: "service-group mb-16",
                div { class: "service-group-head mb-6",
                    h2 { class: "font-mono text-12 tracking-wide uppercase text-ink-secondary", "最近活动" }
                    p { class: "text-13 text-ink-tertiary zh", "这不是审计日志，而是根据最近登记的配置与资源生成的轻量活动视图。" }
                }
                if recent_activity.is_empty() {
                    div { class: "activity-empty-panel zh",
                        "当前还没有任何上游、配置或资源。先建立一条 ACG upstream target，或登记第一批 DDP 资源，平台活动流就会开始形成。"
                    }
                } else {
                    div { class: "activity-list",
                        for item in recent_activity.into_iter() {
                            ActivityItem {
                                eyebrow: item.eyebrow,
                                title: item.title,
                                detail: item.detail,
                                meta: item.meta,
                                to: item.to,
                            }
                        }
                    }
                }
            }

            section { class: "service-note-panel",
                h2 { class: "font-mono text-12 tracking-wide uppercase text-ink-secondary mb-4", "平台节奏" }
                p { class: "text-14 font-light text-ink-tertiary zh leading-[1.8] max-w-[680px]",
                    "控制台平台先保证每个服务都有统一结构、统一状态与最小可用的管理链路，再逐步把各自的多页 system 扩展完整。"
                }
            }
        }
    }
}
