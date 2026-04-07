//! 示例页：Dioxus 原生组件展示
//! 使用 RSX + 现有 site.css 的按钮、卡片、输入等，作为后续接入 Dioxus Components 的占位。

use crate::route::Route;
use dioxus::prelude::*;

#[component]
pub fn ComponentsShowcase() -> Element {
    rsx! {
        section { class: "border-b border-line",
            div { class: "page-wrap py-16",
                p { class: "font-mono text-10 tracking-wide uppercase text-ink-faint mb-8", "示例 · 原生组件" }
                h1 { class: "text-24 font-light text-ink mb-2", "Dioxus 原生组件展示" }
                p { class: "text-14 text-ink-secondary mb-10 max-w-[480px]",
                    "以下为 RSX 与现有设计 token 组合的按钮、卡片、输入等，后续可替换为 Dioxus Components 库组件。"
                }
                div { class: "flex gap-3 mb-12",
                    Link {
                        to: Route::ComponentsShowcase {},
                        class: "text-12 text-ink font-medium",
                        "组件"
                    }
                    Link {
                        to: Route::ChartsShowcase {},
                        class: "text-12 text-ink-tertiary hover:text-ink-secondary",
                        "图表"
                    }
                }

                div { class: "space-y-12",
                    div {
                        p { class: "text-12 text-ink-tertiary mb-4", "按钮" }
                        div { class: "flex flex-wrap gap-3",
                            button { class: "btn-primary", "主要按钮" }
                            button { class: "btn-secondary", "次要按钮" }
                            button { class: "btn-ghost", "幽灵按钮" }
                        }
                    }
                    div {
                        p { class: "text-12 text-ink-tertiary mb-4", "卡片" }
                        div { class: "p-6 rounded-lg border border-line bg-[var(--surface-2)] max-w-[360px]",
                            p { class: "font-medium text-ink mb-2", "卡片标题" }
                            p { class: "text-14 text-ink-secondary", "卡片正文内容，用于展示信息块或列表项摘要。" }
                        }
                    }
                    div {
                        p { class: "text-12 text-ink-tertiary mb-4", "输入框" }
                        input {
                            class: "input-base",
                            r#type: "text",
                            placeholder: "请输入…",
                        }
                    }
                    div {
                        p { class: "text-12 text-ink-tertiary mb-4", "提示区域" }
                        div { class: "p-4 rounded-lg border border-line-strong bg-[var(--accent-faint)] text-14 text-ink-secondary",
                            "这是一段提示或说明文案，可用于 Alert、Callout 等组件。"
                        }
                    }
                }
            }
        }
    }
}
