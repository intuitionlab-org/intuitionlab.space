use crate::components::ServiceStatusChip;
use crate::route::Route;
use dioxus::prelude::*;

#[component]
pub fn ConsoleEntryCard(
    title: String,
    status: String,
    status_tone: String,
    desc: String,
    meta_label: String,
    meta_value: String,
    meta_note: String,
    to: Route,
) -> Element {
    rsx! {
        Link {
            to: to.clone(),
            class: "cap-cell bg-surface-0 px-9 py-8 block hover:bg-surface-1 group",
            div { class: "flex items-baseline justify-between mb-3",
                p { class: "font-mono text-11 tracking-mid uppercase text-ink-secondary/70 group-hover:text-ink-secondary transition-colors duration-500", "{title}" }
                div { class: "flex items-center gap-3",
                    ServiceStatusChip { status: status, tone: status_tone }
                    span { class: "font-mono text-10 text-ink-faint/50 group-hover:text-ink-tertiary group-hover:translate-x-0.5 transition-all duration-500", "→" }
                }
            }
            p { class: "text-13 font-light leading-[1.75] text-ink-tertiary group-hover:text-ink-secondary/60 zh transition-colors duration-500", "{desc}" }
            div { class: "console-entry-meta",
                p { class: "font-mono text-10 tracking-wide uppercase text-ink-faint", "{meta_label}" }
                p { class: "text-18 text-ink font-light", "{meta_value}" }
                p { class: "text-12 text-ink-tertiary zh", "{meta_note}" }
            }
        }
    }
}
