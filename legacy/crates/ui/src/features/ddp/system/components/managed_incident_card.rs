use crate::components::FactChip;
use dioxus::prelude::*;

#[component]
pub fn ManagedDdpIncidentCard(
    incident: intuitionlab_api::DdpIncidentDto,
    on_remove: EventHandler<String>,
) -> Element {
    let id = incident.id.clone();

    rsx! {
        div { class: "object-card",
            div { class: "flex items-baseline justify-between gap-4 flex-wrap",
                h3 { class: "text-16 font-medium text-ink zh", "{incident.title}" }
                span { class: "font-mono text-11 text-ink-faint", "{incident.created_at}" }
            }
            p { class: "text-13 text-ink-secondary zh", "{incident.summary}" }
            div { class: "object-card-facts",
                FactChip { label: "event".to_string(), value: incident.event_id.clone() }
                FactChip { label: "asset".to_string(), value: incident.asset_entry_slug.clone() }
                FactChip { label: "status".to_string(), value: incident.status.clone() }
                FactChip { label: "verdict".to_string(), value: incident.verdict.clone() }
            }
            div { class: "flex justify-between items-center px-1",
                p { class: "text-12 text-ink-faint zh", "删除后仅影响当前进程内处置队列。" }
                button {
                    class: "btn-ghost",
                    onclick: move |_| on_remove.call(id.clone()),
                    "删除"
                }
            }
        }
    }
}
