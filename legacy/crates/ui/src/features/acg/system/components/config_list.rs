use crate::features::acg::shared::AcgConfigCard;
use dioxus::prelude::*;

#[component]
pub fn AcgConfigList(
    items: Vec<intuitionlab_api::AcgConfigDto>,
    loading: bool,
    error: Option<String>,
    empty_message: String,
) -> Element {
    if loading {
        return rsx! {
            div { class: "empty-state-panel zh",
                "正在读取网关配置..."
            }
        };
    }

    if let Some(error) = error {
        return rsx! {
            div { class: "empty-state-panel zh",
                "读取网关列表失败：{error}"
            }
        };
    }

    if items.is_empty() {
        return rsx! {
            div { class: "empty-state-panel zh",
                "{empty_message}"
            }
        };
    }

    rsx! {
        div { class: "space-y-4",
            for config in items.iter() {
                AcgConfigCard { config: config.clone() }
            }
        }
    }
}
