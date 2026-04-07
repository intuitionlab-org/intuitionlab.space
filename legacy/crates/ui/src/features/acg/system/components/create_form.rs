use dioxus::prelude::*;

#[component]
pub fn AcgCreateForm(
    is_editing: bool,
    name: String,
    slug: String,
    host: String,
    upstream_id: String,
    upstream_options: Vec<intuitionlab_api::AcgUpstreamTargetDto>,
    certificate_ref: String,
    environment: String,
    path_mode: String,
    status: String,
    submit_disabled: bool,
    feedback: Option<String>,
    on_name_change: EventHandler<String>,
    on_slug_change: EventHandler<String>,
    on_host_change: EventHandler<String>,
    on_upstream_change: EventHandler<String>,
    on_certificate_ref_change: EventHandler<String>,
    on_environment_change: EventHandler<String>,
    on_path_mode_change: EventHandler<String>,
    on_status_change: EventHandler<String>,
    on_cancel: EventHandler<()>,
    on_submit: EventHandler<()>,
) -> Element {
    rsx! {
        section { class: "surface-panel",
            h2 { class: "font-mono text-12 tracking-wide uppercase text-ink-secondary mb-6",
                if is_editing { "编辑网关" } else { "创建网关" }
            }
            div { class: "space-y-4",
                div {
                    label { class: "block text-12 text-ink-tertiary mb-2 zh", "名称" }
                    input {
                        class: "input-base",
                        r#type: "text",
                        value: "{name}",
                        placeholder: "例如：用户中心网关",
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
                            placeholder: "例如：user-center",
                            oninput: move |evt| on_slug_change.call(evt.value()),
                        }
                    }
                }
                div {
                    label { class: "block text-12 text-ink-tertiary mb-2 zh", "入口主机" }
                    input {
                        class: "input-base",
                        r#type: "text",
                        value: "{host}",
                        placeholder: "例如：user.example.com",
                        oninput: move |evt| on_host_change.call(evt.value()),
                    }
                }
                div {
                    label { class: "block text-12 text-ink-tertiary mb-2 zh", "上游目标" }
                    select {
                        class: "input-base",
                        value: "{upstream_id}",
                        disabled: upstream_options.is_empty(),
                        onchange: move |evt| on_upstream_change.call(evt.value()),
                        option { value: "", if upstream_options.is_empty() { "请先创建上游目标" } else { "选择一个上游目标" } }
                        for upstream in upstream_options.iter() {
                            option {
                                value: upstream.id.clone(),
                                "{upstream.name} · {upstream.base_url}"
                            }
                        }
                    }
                    p { class: "mt-2 text-12 text-ink-faint zh",
                        "入口对象只引用 upstream target；目标地址请在独立上游页中维护。"
                    }
                }
                div {
                    label { class: "block text-12 text-ink-tertiary mb-2 zh", "证书引用" }
                    input {
                        class: "input-base",
                        r#type: "text",
                        value: "{certificate_ref}",
                        placeholder: "例如：cert-prod-user-center",
                        oninput: move |evt| on_certificate_ref_change.call(evt.value()),
                    }
                    p { class: "mt-2 text-12 text-ink-faint zh",
                        "production 外部入口在进入 Ready 前，需要绑定一个稳定的证书引用。"
                    }
                }
                div {
                    label { class: "block text-12 text-ink-tertiary mb-2 zh", "环境" }
                    select {
                        class: "input-base",
                        value: "{environment}",
                        onchange: move |evt| on_environment_change.call(evt.value()),
                        option { value: "production", "production" }
                        option { value: "staging", "staging" }
                        option { value: "testing", "testing" }
                    }
                }
                div {
                    label { class: "block text-12 text-ink-tertiary mb-2 zh", "路径模式" }
                    select {
                        class: "input-base",
                        value: "{path_mode}",
                        onchange: move |evt| on_path_mode_change.call(evt.value()),
                        option { value: "strip_prefix", "strip_prefix" }
                        option { value: "keep_prefix", "keep_prefix" }
                    }
                }
                div {
                    label { class: "block text-12 text-ink-tertiary mb-2 zh",
                        if is_editing { "当前状态" } else { "状态" }
                    }
                    if is_editing {
                        input {
                            class: "input-base",
                            r#type: "text",
                            value: "{status}",
                            readonly: true,
                        }
                        p { class: "mt-2 text-12 text-ink-faint zh", "状态切换请使用对象卡片上的发布动作。" }
                    } else {
                        select {
                            class: "input-base",
                            value: "{status}",
                            onchange: move |evt| on_status_change.call(evt.value()),
                            option { value: "draft", "draft" }
                            option { value: "ready", "ready" }
                            option { value: "disabled", "disabled" }
                        }
                    }
                }
                div { class: "flex flex-wrap gap-3",
                    button {
                        class: "btn-primary",
                        disabled: submit_disabled,
                        onclick: move |_| on_submit.call(()),
                        if is_editing { "保存修改" } else { "创建网关" }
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
