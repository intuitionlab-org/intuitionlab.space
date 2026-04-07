use crate::components::{ActionTile, CapabilityCard, MetricCard, NarrativeCard, PathStep};
use crate::features::insights::InsightRow;
use crate::features::service_catalog::platform_services;
use crate::route::Route;
use dioxus::prelude::*;

#[component]
pub fn Home() -> Element {
    let services = platform_services();
    let acg_configs = use_loader(move || intuitionlab_api::list_acg_configs())?;
    let acg_upstreams = use_loader(move || intuitionlab_api::list_acg_upstream_targets())?;
    let ddp_resources = use_loader(move || intuitionlab_api::list_ddp_resources())?;
    let acg_count = acg_configs.read().len();
    let acg_upstream_count = acg_upstreams.read().len();
    let ddp_count = ddp_resources.read().len();
    let live_count = services
        .iter()
        .filter(|service| service.status == "Live")
        .count();
    let acg_entry_route = if acg_upstream_count == 0 {
        Route::ConsoleAcgUpstreams {}
    } else {
        Route::ConsoleAcg {}
    };
    let acg_entry_meta = if acg_upstream_count == 0 {
        "当前还没有上游对象，适合先建立第一条 upstream target".to_string()
    } else if acg_count == 0 {
        format!(
            "当前已有 {} 个上游对象，适合建立第一条入口配置",
            acg_upstream_count
        )
    } else {
        format!(
            "当前已有 {} 个上游对象、{} 条 ACG 配置",
            acg_upstream_count, acg_count
        )
    };

    rsx! {
        section { class: "relative border-b border-line overflow-hidden",
            div { class: "thesis-depth" }
            div { class: "page-wrap pt-24 pb-28 relative",
                p { class: "thesis-title max-w-[640px] zh",
                    span { class: "text-ink", "突破性论文与生产系统之间的距离" }
                    br {}
                    span { class: "text-ink-tertiary", "不是时间，" }
                    br {}
                    span { class: "text-ink", style: "font-weight:300", "是工程能力。" }
                }
                p { class: "mt-8 text-14 font-light text-ink-secondary leading-[1.8] max-w-[480px] zh",
                    "我们读论文，然后把其中最有价值的部分变成可以跑在生产环境里的系统。（热重载已生效）"
                }
                div { class: "hero-actions mt-8",
                    Link {
                        to: Route::Services {},
                        class: "service-link-primary zh",
                        "浏览服务"
                    }
                    Link {
                        to: Route::ConsoleHome {},
                        class: "service-link-secondary zh",
                        "进入控制台"
                    }
                }
                div { class: "hero-metrics mt-10",
                    MetricCard {
                        label: "服务域".to_string(),
                        value: services.len().to_string(),
                        note: "当前已建立的服务轨道".to_string(),
                    }
                    MetricCard {
                        label: "已上线".to_string(),
                        value: live_count.to_string(),
                        note: "当前处于 Live 状态的服务".to_string(),
                    }
                    MetricCard {
                        label: "控制台".to_string(),
                        value: services.len().to_string(),
                        note: "每个服务都对应一个 system".to_string(),
                    }
                }
            }
        }
        section { class: "border-b border-line",
            div { class: "page-wrap py-16",
                p { class: "font-mono text-10 tracking-wide uppercase text-ink-faint mb-8", "服务能力" }
                div { class: "grid-cap",
                    for service in services.iter() {
                        CapabilityCard {
                            title: service.title.to_string(),
                            desc: service.home_desc.to_string(),
                            to: service.marketing_route.clone()
                        }
                    }
                    CapabilityCard {
                        title: "AI 工程",
                        desc: "模型落地、推理优化、安全对齐 —— 从论文到可部署系统。",
                        to: Route::Services {}
                    }
                    CapabilityCard {
                        title: "技术咨询",
                        desc: "架构评审、技术选型、落地实施 —— 面向企业的深度合作。",
                        to: Route::Services {}
                    }
                }
            }
        }
        section { class: "border-b border-line",
            div { class: "page-wrap py-16",
                p { class: "font-mono text-10 tracking-wide uppercase text-ink-faint mb-4", "用户为什么会来" }
                h2 { class: "page-title zh mb-8",
                    "多数人来这里，不是为了再看一套功能列表。"
                    br {}
                    span { class: "text-ink-tertiary", "而是想更快把边界、风险和下一步讲清楚。" }
                }
                div { class: "narrative-grid",
                    NarrativeCard {
                        eyebrow: "边界".to_string(),
                        title: "先确认系统到底负责什么，不负责什么".to_string(),
                        body: "我们优先帮助你把“控制面”和“真实执行系统”分开，让项目从第一天就少一点架构误解。".to_string(),
                    }
                    NarrativeCard {
                        eyebrow: "风险".to_string(),
                        title: "先降低接入和扩展时的语义漂移".to_string(),
                        body: "无论是网关配置还是欺骗资源，最先失控的往往不是代码，而是命名、路径和交付边界。".to_string(),
                    }
                    NarrativeCard {
                        eyebrow: "结果".to_string(),
                        title: "先拿到可交付的轻控制面，再继续做深".to_string(),
                        body: "我们不先做一套很重的后台，而是先给你一个能被真实系统消费、能继续扩展的操作面。".to_string(),
                    }
                }
            }
        }
        section { class: "border-b border-line",
            div { class: "page-wrap py-16",
                p { class: "font-mono text-10 tracking-wide uppercase text-ink-faint mb-4", "控制台入口" }
                h2 { class: "page-title zh mb-8",
                    "服务介绍不是终点。"
                    br {}
                    span { class: "text-ink-tertiary", "控制台才是实际操作面。" }
                }
                p { class: "text-14 font-light leading-[1.8] text-ink-secondary zh max-w-[680px] mb-12",
                    "你可以先浏览服务，再直接进入平台工作台或某个服务的控制页。当前这套官网控制台保持轻量，但已经具备真实可操作的链路。"
                }
                div { class: "action-grid",
                    ActionTile {
                        eyebrow: "平台工作台".to_string(),
                        title: "查看整体服务状态与最近变更".to_string(),
                        desc: "进入平台级控制台，先判断当前该优先推进哪一条服务链路。".to_string(),
                        meta: format!("当前累计 {} 条配置与资源记录", acg_count + ddp_count),
                        to: Route::ConsoleHome {},
                    }
                    ActionTile {
                        eyebrow: "ACG".to_string(),
                        title: "进入应用控制网关工作台".to_string(),
                        desc: "先维护 upstream target，再组织接入标识和路径策略，交给真实网关系统执行。".to_string(),
                        meta: acg_entry_meta,
                        to: acg_entry_route,
                    }
                    ActionTile {
                        eyebrow: "DDP".to_string(),
                        title: "进入欺骗防御平台资源台".to_string(),
                        desc: "登记资源入口、协议和响应画像，把资源池骨架先组织起来。".to_string(),
                        meta: if ddp_count == 0 {
                            "当前还没有资源，适合建立第一批欺骗对象".to_string()
                        } else {
                            format!("当前已登记 {} 条 DDP 资源", ddp_count)
                        },
                        to: Route::ConsoleDdpResources {},
                    }
                }
            }
        }
        section { class: "border-b border-line",
            div { class: "page-wrap py-16",
                p { class: "font-mono text-10 tracking-wide uppercase text-ink-faint mb-4", "价值路径" }
                h2 { class: "page-title zh mb-8",
                    "我们更看重用户如何走到第一步结果。"
                }
                div { class: "path-grid",
                    PathStep {
                        index: "01".to_string(),
                        title: "先看懂边界".to_string(),
                        body: "先判断这个服务是不是你现在的问题空间，而不是上来就被术语和能力名带着走。".to_string(),
                    }
                    PathStep {
                        index: "02".to_string(),
                        title: "再建立控制面".to_string(),
                        body: "用轻量页面先把最关键的配置或资源对象录出来，形成可交付的第一版结构。".to_string(),
                    }
                    PathStep {
                        index: "03".to_string(),
                        title: "最后接入真实系统".to_string(),
                        body: "真正执行流量、响应和运营逻辑的系统可以在站外继续演进，这里负责把它们组织清楚。".to_string(),
                    }
                }
            }
        }
        section { class: "border-b border-line",
            div { class: "page-wrap py-16",
                div { class: "flex items-baseline justify-between mb-10",
                    p { class: "font-mono text-10 tracking-wide uppercase text-ink-faint", "洞察" }
                    Link {
                        to: Route::Insights {},
                        class: "text-12 text-ink-tertiary hover:text-ink-secondary zh",
                        "查看全部 →"
                    }
                }
                InsightPreviewRow { title: "文章标题 —— 具体到不点进去就能获取信息", date: "2026.03", id: "1" }
                InsightPreviewRow { title: "另一个标题 —— 具体、有观点、体现深度", date: "2026.02", id: "2" }
                InsightPreviewRow { title: "第三条 —— 体现更新频率和持续产出", date: "2026.01", id: "3" }
                InsightPreviewRow { title: "第四条 —— 足够展示连续性，又不至于信息过载", date: "2025.12", id: "4" }
            }
        }
    }
}

#[component]
fn InsightPreviewRow(title: String, date: String, id: String) -> Element {
    rsx! { InsightRow { title: title, date: date, id: id } }
}
