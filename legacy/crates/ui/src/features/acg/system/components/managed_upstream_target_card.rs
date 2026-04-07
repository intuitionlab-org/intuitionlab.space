use crate::features::acg::shared::AcgUpstreamTargetCard;
use dioxus::prelude::*;

#[component]
pub fn ManagedAcgUpstreamTargetCard(
    upstream: intuitionlab_api::AcgUpstreamTargetDto,
    is_editing: bool,
    on_edit: EventHandler<intuitionlab_api::AcgUpstreamTargetDto>,
    on_remove: EventHandler<String>,
) -> Element {
    let id = upstream.id.clone();
    let remove_id = id.clone();

    rsx! {
        div { class: "space-y-3",
            AcgUpstreamTargetCard { upstream: upstream.clone() }
            div { class: "flex justify-between items-center px-1",
                p { class: "text-12 text-ink-faint zh", "删除前请先确认没有网关配置仍在引用这个上游目标。" }
                div { class: "flex gap-3",
                    button {
                        class: "btn-secondary",
                        onclick: move |_| on_edit.call(upstream.clone()),
                        if is_editing { "编辑中" } else { "编辑" }
                    }
                    button {
                        class: "btn-ghost",
                        onclick: move |_| on_remove.call(remove_id.clone()),
                        "删除"
                    }
                }
            }
        }
    }
}
