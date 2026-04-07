use crate::features::acg::shared::AcgConfigCard;
use dioxus::prelude::*;

#[component]
pub fn ManagedAcgConfigCard(
    config: intuitionlab_api::AcgConfigDto,
    is_editing: bool,
    on_edit: EventHandler<intuitionlab_api::AcgConfigDto>,
    on_remove: EventHandler<String>,
    on_status_change: EventHandler<(String, String)>,
) -> Element {
    let id = config.id.clone();
    let status_id = id.clone();
    let remove_id = id.clone();
    let ready_block_reason = ready_block_reason(&config);
    let next_action = match config.status.as_str() {
        "draft" if ready_block_reason.is_none() => Some(("标记 Ready", "ready")),
        "ready" => Some(("停用", "disabled")),
        "disabled" if ready_block_reason.is_none() => Some(("重新启用", "ready")),
        _ => None,
    };

    rsx! {
        div { class: "space-y-3",
            AcgConfigCard { config: config.clone() }
            div { class: "flex justify-between items-center px-1",
                p { class: "text-12 text-ink-faint zh",
                    if let Some(reason) = ready_block_reason {
                        "{reason}"
                    } else {
                        "删除后仅影响当前进程内配置。"
                    }
                }
                div { class: "flex gap-3",
                    button {
                        class: "btn-secondary",
                        onclick: move |_| on_edit.call(config.clone()),
                        if is_editing { "编辑中" } else { "编辑" }
                    }
                    if let Some((label, target_status)) = next_action {
                        button {
                            class: "btn-secondary",
                            onclick: move |_| on_status_change.call((status_id.clone(), target_status.to_string())),
                            "{label}"
                        }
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

fn ready_block_reason(config: &intuitionlab_api::AcgConfigDto) -> Option<&'static str> {
    let is_waiting_for_ready = matches!(config.status.as_str(), "draft" | "disabled");
    let is_external_production =
        config.environment == "production" && !config.host.ends_with(".internal");
    let has_certificate = config
        .certificate_ref
        .as_deref()
        .is_some_and(|value| !value.trim().is_empty());

    if is_waiting_for_ready && is_external_production && !has_certificate {
        Some("生产外部入口缺少证书引用，当前不能进入 Ready。")
    } else {
        None
    }
}
