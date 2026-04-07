use crate::components::FactChip;
use dioxus::prelude::*;

#[component]
pub fn ManagedDdpEventCard(
    event: intuitionlab_api::DdpEventDto,
    on_remove: EventHandler<String>,
) -> Element {
    let id = event.id.clone();

    rsx! {
        div { class: "object-card",
            div { class: "flex items-baseline justify-between gap-4 flex-wrap",
                h3 { class: "text-16 font-medium text-ink zh", "{event.title}" }
                span { class: "font-mono text-11 text-ink-faint", "{event.observed_at}" }
            }
            p { class: "text-13 text-ink-secondary zh", "{event.summary}" }
            div { class: "object-card-facts",
                FactChip { label: "asset".to_string(), value: event.asset_entry_slug.clone() }
                FactChip { label: "source".to_string(), value: event.source_ip.clone() }
                FactChip { label: "phase".to_string(), value: event.attack_phase.clone() }
                FactChip { label: "risk".to_string(), value: event.risk_level.clone() }
                FactChip { label: "status".to_string(), value: event.status.clone() }
            }
            div { class: "flex justify-between items-center px-1",
                p { class: "text-12 text-ink-faint zh", "删除后仅影响当前进程内事件记录。" }
                button {
                    class: "btn-ghost",
                    onclick: move |_| on_remove.call(id.clone()),
                    "删除"
                }
            }
        }
    }
}
