use crate::components::{MetricCard, NarrativeCard, PathStep, ServiceDirectoryCard};
use crate::features::service_catalog::platform_services;
use crate::features::{
    acg::{
        AcgConsoleConfigsPage, AcgConsoleOverviewPage, AcgConsoleUpstreamsPage, AcgMarketingPage,
    },
    ddp::{
        DdpConsoleEventsPage, DdpConsoleIncidentsPage, DdpConsoleOverviewPage,
        DdpConsoleResourcesPage, DdpMarketingPage,
    },
};
use dioxus::prelude::*;

#[component]
pub fn Services() -> Element {
    let services = platform_services();
    let live_count = services
        .iter()
        .filter(|service| service.status == "Live")
        .count();
    let preview_count = services
        .iter()
        .filter(|service| service.status == "Preview")
        .count();
    let live_services = services
        .iter()
        .filter(|service| service.status == "Live")
        .cloned()
        .collect::<Vec<_>>();
    let preview_services = services
        .iter()
        .filter(|service| service.status == "Preview")
        .cloned()
        .collect::<Vec<_>>();

    rsx! {
        div { class: "page-wrap py-16",
            p { class: "font-mono text-10 tracking-wide uppercase text-ink-faint mb-4", "服务" }
            h1 { class: "page-title zh mb-16",
                "我们把研究能力组织成可理解、可接入、可维护的产品服务。"
                br {}
                span { class: "text-ink-tertiary", "官网是入口，控制台是操作面。" }
            }
            p { class: "text-14 font-light leading-[1.8] text-ink-secondary zh max-w-[680px] mb-12",
                "每个服务都由两张表面构成：`services/*` 负责解释服务，`console/*` 负责提供实际操作入口。"
            }

            div { class: "service-metrics mb-12",
                MetricCard {
                    label: "服务总数".to_string(),
                    value: services.len().to_string(),
                    note: "当前纳入平台结构的服务域".to_string(),
                }
                MetricCard {
                    label: "Live".to_string(),
                    value: live_count.to_string(),
                    note: "当前已可直接使用的服务".to_string(),
                }
                MetricCard {
                    label: "Preview".to_string(),
                    value: preview_count.to_string(),
                    note: "已建立骨架、仍在推进中的服务".to_string(),
                }
            }

            section { class: "service-group mb-16",
                div { class: "service-group-head mb-6",
                    h2 { class: "font-mono text-12 tracking-wide uppercase text-ink-secondary", "已上线服务" }
                    p { class: "text-13 text-ink-tertiary zh", "可立即进入控制台并开始使用。" }
                }
                div { class: "service-directory",
                    for service in live_services.iter() {
                        ServiceDirectoryCard {
                            title: service.title.to_string(),
                            status: service.status.to_string(),
                            status_tone: service.status_tone.to_string(),
                            desc: service.services_desc.to_string(),
                            marketing_to: service.marketing_route.clone(),
                            console_to: service.console_route.clone(),
                        }
                    }
                }
            }

            section { class: "service-group mb-16",
                div { class: "service-group-head mb-6",
                    h2 { class: "font-mono text-12 tracking-wide uppercase text-ink-secondary", "预览中服务" }
                    p { class: "text-13 text-ink-tertiary zh", "已建立营销面与系统骨架，可继续逐步补齐能力。" }
                }
                div { class: "service-directory",
                    for service in preview_services.iter() {
                        ServiceDirectoryCard {
                            title: service.title.to_string(),
                            status: service.status.to_string(),
                            status_tone: service.status_tone.to_string(),
                            desc: service.services_desc.to_string(),
                            marketing_to: service.marketing_route.clone(),
                            console_to: service.console_route.clone(),
                        }
                    }
                }
            }

            section { class: "service-group mb-16",
                div { class: "service-group-head mb-6",
                    h2 { class: "font-mono text-12 tracking-wide uppercase text-ink-secondary", "需求地图" }
                    p { class: "text-13 text-ink-tertiary zh", "用户通常不是直接“购买一个服务”，而是在推进一条从不确定到可交付的路径。" }
                }
                div { class: "path-grid",
                    PathStep {
                        index: "01".to_string(),
                        title: "先把边界讲清楚".to_string(),
                        body: "先明确什么在站内控制面解决，什么交给真实网关系统或欺骗系统继续执行。".to_string(),
                    }
                    PathStep {
                        index: "02".to_string(),
                        title: "再把对象组织起来".to_string(),
                        body: "不管是网关配置还是欺骗资源，先形成统一命名、路径和分组方式，后续扩展才不会漂。".to_string(),
                    }
                    PathStep {
                        index: "03".to_string(),
                        title: "最后再扩能力深度".to_string(),
                        body: "当控制面已经清晰可交付，再继续扩多页 system、分析能力和更复杂的运营逻辑。".to_string(),
                    }
                }
            }

            section { class: "service-group mb-16",
                div { class: "service-group-head mb-6",
                    h2 { class: "font-mono text-12 tracking-wide uppercase text-ink-secondary", "用户最终想买到什么" }
                    p { class: "text-13 text-ink-tertiary zh", "对外展示的不是功能总数，而是更快获得结构、边界和第一步成果。" }
                }
                div { class: "narrative-grid",
                    NarrativeCard {
                        eyebrow: "可理解".to_string(),
                        title: "让团队先统一语言".to_string(),
                        body: "服务页的第一价值不是解释所有细节，而是让平台、研发和安全团队先讲同一套边界语言。".to_string(),
                    }
                    NarrativeCard {
                        eyebrow: "可接入".to_string(),
                        title: "让真实系统更容易接手".to_string(),
                        body: "控制台产出的配置和资源对象必须足够清晰，才能被站外真实系统稳定消费。".to_string(),
                    }
                    NarrativeCard {
                        eyebrow: "可维护".to_string(),
                        title: "让后续扩展不失控".to_string(),
                        body: "我们更看重命名、分组和操作节奏能否持续，而不是一开始就堆一套很重的后台。".to_string(),
                    }
                }
            }

            section { class: "service-note-panel" ,
                h2 { class: "font-mono text-12 tracking-wide uppercase text-ink-secondary mb-4", "平台延展" }
                p { class: "text-14 font-light text-ink-tertiary zh leading-[1.8] max-w-[680px]",
                    "AI 工程、平台能力、技术咨询等能力会继续作为服务域加入同一结构：一套 marketing 页面，一套 system 控制台，以及共享的业务与界面组件。"
                }
            }
        }
    }
}

#[component]
pub fn ServicesDdp() -> Element {
    rsx! { DdpMarketingPage {} }
}

#[component]
pub fn ServicesAcg() -> Element {
    rsx! { AcgMarketingPage {} }
}

#[component]
pub fn ConsoleAcg() -> Element {
    rsx! { AcgConsoleOverviewPage {} }
}

#[component]
pub fn ConsoleAcgUpstreams() -> Element {
    rsx! { AcgConsoleUpstreamsPage {} }
}

#[component]
pub fn ConsoleAcgConfigs() -> Element {
    rsx! { AcgConsoleConfigsPage {} }
}

#[component]
pub fn ConsoleDdp() -> Element {
    rsx! { DdpConsoleOverviewPage {} }
}

#[component]
pub fn ConsoleDdpResources() -> Element {
    rsx! { DdpConsoleResourcesPage {} }
}

#[component]
pub fn ConsoleDdpEvents() -> Element {
    rsx! { DdpConsoleEventsPage {} }
}

#[component]
pub fn ConsoleDdpIncidents() -> Element {
    rsx! { DdpConsoleIncidentsPage {} }
}
