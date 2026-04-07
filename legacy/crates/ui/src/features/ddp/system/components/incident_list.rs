use crate::features::ddp::system::components::ManagedDdpIncidentCard;
use dioxus::prelude::*;

#[component]
pub fn DdpIncidentList(
    groups: Vec<(String, String, Vec<intuitionlab_api::DdpIncidentDto>)>,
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
            for (group_title, group_note, incidents) in groups.into_iter() {
                section { class: "object-group-section",
                    div { class: "object-group-head",
                        h3 { class: "object-group-title zh", "{group_title}" }
                        p { class: "object-group-note zh", "{group_note}" }
                    }
                    div { class: "space-y-4",
                        for incident in incidents.into_iter() {
                            ManagedDdpIncidentCard {
                                incident: incident,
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
