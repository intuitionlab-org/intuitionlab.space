use crate::components::ConsoleShell;
use crate::features::service_catalog::find_service;
use crate::route::Route;
use dioxus::prelude::*;

#[component]
pub fn AcgConsoleShell(
    title: String,
    summary: String,
    active: String,
    children: Element,
) -> Element {
    let service = find_service("acg").expect("acg service should exist in catalog");
    let is_overview = active == "overview";
    let is_upstreams = active == "upstreams";
    let is_configs = active == "configs";

    rsx! {
        ConsoleShell {
            eyebrow: "控制台 · 应用控制网关".to_string(),
            title: title,
            summary: summary,
            status: service.status.to_string(),
            status_tone: service.status_tone.to_string(),
            marketing_route: Route::ServicesAcg {},
            tabs: rsx! {
                Link {
                    to: Route::ConsoleAcg {},
                    class: if is_overview { "console-tab current zh" } else { "console-tab zh" },
                    "总览"
                }
                Link {
                    to: Route::ConsoleAcgUpstreams {},
                    class: if is_upstreams { "console-tab current zh" } else { "console-tab zh" },
                    "上游"
                }
                Link {
                    to: Route::ConsoleAcgConfigs {},
                    class: if is_configs { "console-tab current zh" } else { "console-tab zh" },
                    "配置"
                }
            },
            {children}
        }
    }
}
