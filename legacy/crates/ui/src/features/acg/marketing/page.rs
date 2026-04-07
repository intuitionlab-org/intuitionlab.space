use crate::components::{MarketingPanel, NarrativeCard, ServiceMarketingShell};
use crate::features::service_catalog::find_service;
use crate::route::Route;
use dioxus::prelude::*;

#[component]
pub fn AcgMarketingPage() -> Element {
    let service = find_service("acg").expect("acg service should exist in catalog");

    rsx! {
        div {
            ServiceMarketingShell {
                eyebrow: "应用控制网关".to_string(),
                title: "统一管理你的应用控制网关配置".to_string(),
                summary: "我们提供一套轻量控制面，用于管理应用控制网关的接入标识、upstream target 与路径策略。真实的网关系统可据此读取配置并处理业务流量。".to_string(),
                status: service.status.to_string(),
                status_tone: service.status_tone.to_string(),
                primary_cta_label: "进入网关控制台 →".to_string(),
                primary_cta_to: Route::ConsoleAcg {},
                left: rsx! {
                    MarketingPanel { title: "你能管理什么".to_string(),
                        div { class: "space-y-4 text-13 text-ink-secondary zh",
                            p { "1. 为不同应用或环境定义独立的控制网关 slug。" }
                            p { "2. 把真实业务目标建模成可复用的 upstream target。" }
                            p { "3. 约定路径策略，例如是否剥离接入前缀。" }
                            p { "4. 在控制台中分别维护上游对象和入口配置。" }
                        }
                    }
                },
                right: rsx! {
                    MarketingPanel { title: "适用方式".to_string(),
                        div { class: "space-y-4 text-13 text-ink-secondary zh",
                            p { "这不是在站内直接承载真实网关流量。" }
                            p { "它更像一个配置与管理平面，供真实应用层网关系统读取并执行。" }
                            p { "因此这里解决的是“如何配置”，而不是“如何代理转发”。" }
                        }
                    }
                },
            }
            div { class: "page-wrap pb-16",
                div { class: "narrative-grid",
                    NarrativeCard {
                        eyebrow: "你可能卡住了".to_string(),
                        title: "接入边界总在会议里被反复解释".to_string(),
                        body: "当应用入口、upstream target 和路径策略没有形成统一控制面时，团队很容易在不同环境里反复口头对齐。".to_string(),
                    }
                    NarrativeCard {
                        eyebrow: "你最终拿到".to_string(),
                        title: "一套可交付给真实网关的清晰配置".to_string(),
                        body: "你拿到的不是“站内代理能力”，而是一份能被真实应用控制网关系统稳定消费的配置结构。".to_string(),
                    }
                    NarrativeCard {
                        eyebrow: "下一步".to_string(),
                        title: "先建立第一条规范记录".to_string(),
                        body: "先建立一条 upstream target，再用入口配置去引用它，后续再继续扩复杂策略。".to_string(),
                    }
                }
            }
        }
    }
}
