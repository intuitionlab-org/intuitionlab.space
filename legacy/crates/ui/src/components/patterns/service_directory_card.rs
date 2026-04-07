use crate::components::ServiceStatusChip;
use crate::route::Route;
use dioxus::prelude::*;

#[component]
pub fn ServiceDirectoryCard(
    title: String,
    status: String,
    status_tone: String,
    desc: String,
    marketing_to: Route,
    console_to: Route,
) -> Element {
    rsx! {
        div { class: "service-card",
            div { class: "service-card-head",
                p { class: "font-mono text-11 tracking-mid uppercase text-ink-secondary", "{title}" }
                ServiceStatusChip { status: status, tone: status_tone }
            }
            p { class: "service-card-desc zh", "{desc}" }
            div { class: "service-card-actions",
                Link {
                    to: marketing_to.clone(),
                    class: "service-link-primary zh",
                    "查看服务"
                }
                Link {
                    to: console_to.clone(),
                    class: "service-link-secondary zh",
                    "进入控制台"
                }
            }
        }
    }
}
