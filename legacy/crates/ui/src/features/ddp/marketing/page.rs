use crate::components::{MarketingPanel, NarrativeCard, ServiceMarketingShell};
use crate::features::service_catalog::find_service;
use crate::route::Route;
use dioxus::prelude::*;

#[component]
pub fn DdpMarketingPage() -> Element {
    let service = find_service("ddp").expect("ddp service should exist in catalog");

    rsx! {
        div {
            ServiceMarketingShell {
                eyebrow: "欺骗防御平台".to_string(),
                title: "欺骗资源编排 + 行为分析 + 运营控制台".to_string(),
                summary: "面向欺骗防御平台的资源组织、代理接入、流量分析与运营控制。当前仓库先提供服务说明与控制台结构骨架，后续逐步把能力补齐。".to_string(),
                status: service.status.to_string(),
                status_tone: service.status_tone.to_string(),
                primary_cta_label: "查看控制台骨架 →".to_string(),
                primary_cta_to: Route::ConsoleDdp {},
                left: rsx! {
                    MarketingPanel { title: "服务能力".to_string(),
                        div { class: "space-y-4 text-13 text-ink-secondary zh",
                            p { "1. 管理欺骗资源池与诱捕表面。" }
                            p { "2. 接入代理流量与行为日志。" }
                            p { "3. 面向攻击路径与访问模式做分析。" }
                            p { "4. 将研究能力沉淀为可操作系统。" }
                        }
                    }
                },
                right: rsx! {
                    MarketingPanel { title: "当前状态".to_string(),
                        div { class: "space-y-4 text-13 text-ink-secondary zh",
                            p { "控制台骨架已预留，后续可在同一 feature 下继续完善资源、流量、分析等多页系统。" }
                        }
                    }
                },
            }
            div { class: "page-wrap pb-16",
                div { class: "narrative-grid",
                    NarrativeCard {
                        eyebrow: "你可能卡住了".to_string(),
                        title: "资源对象没有被系统性组织起来".to_string(),
                        body: "很多欺骗场景不是缺一个资源，而是缺少一套能描述协议、入口和响应画像的统一资源结构。".to_string(),
                    }
                    NarrativeCard {
                        eyebrow: "你最终拿到".to_string(),
                        title: "一套可继续扩展的资源骨架".to_string(),
                        body: "你拿到的是一个能继续长出流量、分析和运营视图的资源池结构，而不是散落的研究资产。".to_string(),
                    }
                    NarrativeCard {
                        eyebrow: "下一步".to_string(),
                        title: "先做出第一批可命名、可分组、可分析的资源".to_string(),
                        body: "先让资源对象变得可被讨论、可被记录、可被继续接入，后续分析能力才有真正落点。".to_string(),
                    }
                }
            }
        }
    }
}
