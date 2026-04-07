use crate::components::ConsoleShell;
use crate::features::service_catalog::find_service;
use crate::route::Route;
use dioxus::prelude::*;

#[component]
pub fn DdpConsoleShell(
    title: String,
    summary: String,
    active: String,
    children: Element,
) -> Element {
    let service = find_service("ddp").expect("ddp service should exist in catalog");
    let is_overview = active == "overview";
    let is_resources = active == "resources";
    let is_events = active == "events";
    let is_incidents = active == "incidents";

    rsx! {
        ConsoleShell {
            eyebrow: "控制台 · 欺骗防御平台".to_string(),
            title: title,
            summary: summary,
            status: service.status.to_string(),
            status_tone: service.status_tone.to_string(),
            marketing_route: Route::ServicesDdp {},
            tabs: rsx! {
                Link {
                    to: Route::ConsoleDdp {},
                    class: if is_overview { "console-tab current zh" } else { "console-tab zh" },
                    "总览"
                }
                Link {
                    to: Route::ConsoleDdpResources {},
                    class: if is_resources { "console-tab current zh" } else { "console-tab zh" },
                    "资源"
                }
                Link {
                    to: Route::ConsoleDdpEvents {},
                    class: if is_events { "console-tab current zh" } else { "console-tab zh" },
                    "事件"
                }
                Link {
                    to: Route::ConsoleDdpIncidents {},
                    class: if is_incidents { "console-tab current zh" } else { "console-tab zh" },
                    "处置"
                }
            },
            {children}
        }
    }
}
