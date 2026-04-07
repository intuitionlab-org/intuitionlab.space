use crate::components::FactChip;
use dioxus::prelude::*;

#[component]
pub fn DdpResourceCard(resource: intuitionlab_api::DdpResourceDto) -> Element {
    rsx! {
        div { class: "object-card",
            div { class: "flex items-baseline justify-between gap-4 flex-wrap",
                h3 { class: "text-16 font-medium text-ink zh", "{resource.name}" }
                span { class: "font-mono text-11 text-ink-faint", "{resource.created_at}" }
            }
            div { class: "object-card-facts mt-3",
                FactChip { label: "protocol".to_string(), value: resource.protocol.clone() }
                FactChip { label: "entry".to_string(), value: resource.entry_slug.clone() }
                FactChip { label: "zone".to_string(), value: resource.deployment_zone.clone() }
                FactChip { label: "profile".to_string(), value: resource.response_profile.clone() }
                FactChip { label: "status".to_string(), value: resource.status.clone() }
                for tag in resource.tags.iter() {
                    FactChip { label: "tag".to_string(), value: tag.clone() }
                }
            }
        }
    }
}
