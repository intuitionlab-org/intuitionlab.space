use crate::features::ddp::shared::DdpResourceCard;
use dioxus::prelude::*;

#[component]
pub fn DdpResourceList(
    items: Vec<intuitionlab_api::DdpResourceDto>,
    empty_message: String,
) -> Element {
    if items.is_empty() {
        return rsx! {
            div { class: "empty-state-panel zh",
                "{empty_message}"
            }
        };
    }

    rsx! {
        div { class: "space-y-4",
            for resource in items.iter() {
                DdpResourceCard { resource: resource.clone() }
            }
        }
    }
}
