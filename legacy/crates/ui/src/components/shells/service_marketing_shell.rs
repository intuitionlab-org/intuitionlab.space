use crate::components::ServiceStatusChip;
use crate::route::Route;
use dioxus::prelude::*;

#[component]
pub fn ServiceMarketingShell(
    eyebrow: String,
    title: String,
    summary: String,
    status: String,
    status_tone: String,
    primary_cta_label: String,
    primary_cta_to: Route,
    left: Element,
    right: Element,
) -> Element {
    rsx! {
        div { class: "page-wrap py-16",
            div { class: "service-shell-headline mb-4",
                p { class: "font-mono text-10 tracking-wide uppercase text-ink-faint", "{eyebrow}" }
                ServiceStatusChip { status: status, tone: status_tone }
            }
            h1 { class: "page-title zh mb-8", "{title}" }
            p { class: "text-14 font-light leading-[1.8] text-ink-secondary zh max-w-[680px] mb-12", "{summary}" }

            div { class: "marketing-grid",
                {left}
                div {
                    {right}
                    Link {
                        to: primary_cta_to,
                        class: "inline-block mt-6 text-12 text-accent hover:underline zh",
                        "{primary_cta_label}"
                    }
                }
            }
        }
    }
}
