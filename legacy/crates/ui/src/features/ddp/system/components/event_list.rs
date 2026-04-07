use crate::features::ddp::system::components::ManagedDdpEventCard;
use dioxus::prelude::*;

#[component]
pub fn DdpEventList(
    groups: Vec<(String, String, Vec<intuitionlab_api::DdpEventDto>)>,
    on_remove: EventHandler<String>,
    empty_message: String,
) -> Element {
    if groups.is_empty() {
        return rsx! {
            div { class: "empty-state-panel zh",
                "{empty_message}"
            }
        };
    }

    rsx! {
        div { class: "grouped-object-list",
            for (group_title, group_note, events) in groups.into_iter() {
                section { class: "object-group-section",
                    div { class: "object-group-head",
                        h3 { class: "object-group-title zh", "{group_title}" }
                        p { class: "object-group-note zh", "{group_note}" }
                    }
                    div { class: "space-y-4",
                        for event in events.into_iter() {
                            ManagedDdpEventCard {
                                event: event,
                                on_remove: {
                                    let on_remove = on_remove.clone();
                                    move |id| on_remove.call(id)
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
