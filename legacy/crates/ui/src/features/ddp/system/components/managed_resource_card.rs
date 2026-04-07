use crate::features::ddp::shared::DdpResourceCard;
use dioxus::prelude::*;

#[component]
pub fn ManagedDdpResourceCard(
    resource: intuitionlab_api::DdpResourceDto,
    on_remove: EventHandler<String>,
) -> Element {
    let id = resource.id.clone();

    rsx! {
        div { class: "space-y-3",
            DdpResourceCard { resource: resource.clone() }
            div { class: "flex justify-between items-center px-1",
                p { class: "text-12 text-ink-faint zh", "删除后仅影响当前进程内资源配置。" }
                button {
                    class: "btn-ghost",
                    onclick: move |_| on_remove.call(id.clone()),
                    "删除"
                }
            }
        }
    }
}
