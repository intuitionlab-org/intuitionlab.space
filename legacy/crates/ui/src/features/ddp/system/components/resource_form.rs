use dioxus::prelude::*;

#[component]
pub fn DdpResourceForm(
    name: String,
    protocol: String,
    entry_slug: String,
    response_profile: String,
    deployment_zone: String,
    status: String,
    tags: String,
    feedback: Option<String>,
    on_name_change: EventHandler<String>,
    on_protocol_change: EventHandler<String>,
    on_entry_slug_change: EventHandler<String>,
    on_response_profile_change: EventHandler<String>,
    on_deployment_zone_change: EventHandler<String>,
    on_status_change: EventHandler<String>,
    on_tags_change: EventHandler<String>,
    on_submit: EventHandler<()>,
) -> Element {
    rsx! {
        section { class: "surface-panel",
            h2 { class: "font-mono text-12 tracking-wide uppercase text-ink-secondary mb-6", "新增资源" }
            div { class: "space-y-4",
                div {
                    label { class: "block text-12 text-ink-tertiary mb-2 zh", "名称" }
                    input {
                        class: "input-base",
                        r#type: "text",
                        value: "{name}",
                        placeholder: "例如：模拟门户",
                        oninput: move |evt| on_name_change.call(evt.value()),
                    }
                }
                div {
                    label { class: "block text-12 text-ink-tertiary mb-2 zh", "协议" }
                    input {
                        class: "input-base",
                        r#type: "text",
                        value: "{protocol}",
                        placeholder: "例如：http",
                        oninput: move |evt| on_protocol_change.call(evt.value()),
                    }
                }
                div {
                    label { class: "block text-12 text-ink-tertiary mb-2 zh", "接入标识" }
                    input {
                        class: "input-base",
                        r#type: "text",
                        value: "{entry_slug}",
                        placeholder: "例如：portal-http",
                        oninput: move |evt| on_entry_slug_change.call(evt.value()),
                    }
                }
                div {
                    label { class: "block text-12 text-ink-tertiary mb-2 zh", "响应画像" }
                    input {
                        class: "input-base",
                        r#type: "text",
                        value: "{response_profile}",
                        placeholder: "例如：credential-harvest",
                        oninput: move |evt| on_response_profile_change.call(evt.value()),
                    }
                }
                div {
                    label { class: "block text-12 text-ink-tertiary mb-2 zh", "部署区域" }
                    select {
                        class: "input-base",
                        value: "{deployment_zone}",
                        onchange: move |evt| on_deployment_zone_change.call(evt.value()),
                        option { value: "internet_edge", "internet_edge" }
                        option { value: "intranet", "intranet" }
                        option { value: "datacenter", "datacenter" }
                        option { value: "industrial", "industrial" }
                    }
                }
                div {
                    label { class: "block text-12 text-ink-tertiary mb-2 zh", "状态" }
                    select {
                        class: "input-base",
                        value: "{status}",
                        onchange: move |evt| on_status_change.call(evt.value()),
                        option { value: "draft", "draft" }
                        option { value: "active", "active" }
                        option { value: "retired", "retired" }
                    }
                }
                div {
                    label { class: "block text-12 text-ink-tertiary mb-2 zh", "标签" }
                    input {
                        class: "input-base",
                        r#type: "text",
                        value: "{tags}",
                        placeholder: "例如：edge, phishing, high-value",
                        oninput: move |evt| on_tags_change.call(evt.value()),
                    }
                }
                button {
                    class: "btn-primary",
                    onclick: move |_| on_submit.call(()),
                    "创建资源"
                }
                if let Some(message) = feedback.as_ref() {
                    p { class: "text-12 text-ink-tertiary zh", "{message}" }
                }
            }
        }
    }
}
