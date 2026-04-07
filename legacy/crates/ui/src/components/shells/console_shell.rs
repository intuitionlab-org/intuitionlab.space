use crate::components::ServiceStatusChip;
use crate::route::Route;
use dioxus::prelude::*;

#[component]
pub fn ConsoleShell(
    eyebrow: String,
    title: String,
    summary: String,
    status: String,
    status_tone: String,
    marketing_route: Route,
    tabs: Element,
    children: Element,
) -> Element {
    rsx! {
        div { class: "page-wrap py-16",
            div { class: "service-shell-headline mb-4",
                p { class: "font-mono text-10 tracking-wide uppercase text-ink-faint", "{eyebrow}" }
                ServiceStatusChip { status: status, tone: status_tone }
            }
            div { class: "console-head mb-10",
                div {
                    h1 { class: "page-title zh mb-3", "{title}" }
                    p { class: "text-14 font-light leading-[1.8] text-ink-secondary zh max-w-[680px]", "{summary}" }
                }
                div { class: "console-head-actions",
                    Link {
                        to: marketing_route,
                        class: "console-link zh",
                        "查看服务介绍"
                    }
                }
            }

            div { class: "console-tabs mb-10",
                {tabs}
            }

            {children}
        }
    }
}
