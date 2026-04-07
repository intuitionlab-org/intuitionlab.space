use dioxus::prelude::*;

#[component]
pub fn AcgUpstreamTargetForm(
    is_editing: bool,
    name: String,
    slug: String,
    base_url: String,
    zone: String,
    feedback: Option<String>,
    on_name_change: EventHandler<String>,
    on_slug_change: EventHandler<String>,
    on_base_url_change: EventHandler<String>,
    on_zone_change: EventHandler<String>,
    on_cancel: EventHandler<()>,
    on_submit: EventHandler<()>,
) -> Element {
    rsx! {
        section { class: "surface-panel",
            h2 { class: "font-mono text-12 tracking-wide uppercase text-ink-secondary mb-6",
                if is_editing { "编辑上游目标" } else { "创建上游目标" }
            }
            div { class: "space-y-4",
                div {
                    label { class: "block text-12 text-ink-tertiary mb-2 zh", "名称" }
                    input {
                        class: "input-base",
                        r#type: "text",
                        value: "{name}",
                        placeholder: "例如：用户中心服务集群",
                        oninput: move |evt| on_name_change.call(evt.value()),
                    }
                }
                div {
                    label { class: "block text-12 text-ink-tertiary mb-2 zh", "Slug" }
                    if is_editing {
                        input {
                            class: "input-base",
                            r#type: "text",
                            value: "{slug}",
                            readonly: true,
                        }
                        p { class: "mt-2 text-12 text-ink-faint zh", "Slug 在本轮编辑中保持稳定，不支持重命名。" }
                    } else {
                        input {
                            class: "input-base",
                            r#type: "text",
                            value: "{slug}",
                            placeholder: "例如：user-center-origin",
                            oninput: move |evt| on_slug_change.call(evt.value()),
                        }
                    }
                }
                div {
                    label { class: "block text-12 text-ink-tertiary mb-2 zh", "目标地址" }
                    input {
                        class: "input-base",
                        r#type: "text",
                        value: "{base_url}",
                        placeholder: "https://user-center.internal",
                        oninput: move |evt| on_base_url_change.call(evt.value()),
                    }
                }
                div {
                    label { class: "block text-12 text-ink-tertiary mb-2 zh", "归属区域" }
                    select {
                        class: "input-base",
                        value: "{zone}",
                        onchange: move |evt| on_zone_change.call(evt.value()),
                        option { value: "internal", "internal" }
                        option { value: "partner", "partner" }
                        option { value: "public_cloud", "public_cloud" }
                    }
                }
                div { class: "flex flex-wrap gap-3",
                    button {
                        class: "btn-primary",
                        onclick: move |_| on_submit.call(()),
                        if is_editing { "保存上游" } else { "创建上游" }
                    }
                    if is_editing {
                        button {
                            class: "btn-secondary",
                            onclick: move |_| on_cancel.call(()),
                            "取消编辑"
                        }
                    }
                }
                if let Some(message) = feedback.as_ref() {
                    p { class: "text-12 text-ink-tertiary zh", "{message}" }
                }
            }
        }
    }
}
