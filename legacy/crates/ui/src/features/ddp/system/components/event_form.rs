use dioxus::prelude::*;

#[component]
pub fn DdpEventForm(
    asset_entry_slug: String,
    title: String,
    source_ip: String,
    attack_phase: String,
    risk_level: String,
    status: String,
    summary: String,
    feedback: Option<String>,
    on_asset_entry_slug_change: EventHandler<String>,
    on_title_change: EventHandler<String>,
    on_source_ip_change: EventHandler<String>,
    on_attack_phase_change: EventHandler<String>,
    on_risk_level_change: EventHandler<String>,
    on_status_change: EventHandler<String>,
    on_summary_change: EventHandler<String>,
    on_submit: EventHandler<()>,
) -> Element {
    rsx! {
        section { class: "surface-panel",
            h2 { class: "font-mono text-12 tracking-wide uppercase text-ink-secondary mb-6", "记录事件" }
            div { class: "space-y-4",
                div {
                    label { class: "block text-12 text-ink-tertiary mb-2 zh", "关联资源标识" }
                    input {
                        class: "input-base",
                        r#type: "text",
                        value: "{asset_entry_slug}",
                        placeholder: "例如：portal-login",
                        oninput: move |evt| on_asset_entry_slug_change.call(evt.value()),
                    }
                }
                div {
                    label { class: "block text-12 text-ink-tertiary mb-2 zh", "事件标题" }
                    input {
                        class: "input-base",
                        r#type: "text",
                        value: "{title}",
                        placeholder: "例如：可疑登录尝试",
                        oninput: move |evt| on_title_change.call(evt.value()),
                    }
                }
                div {
                    label { class: "block text-12 text-ink-tertiary mb-2 zh", "来源地址" }
                    input {
                        class: "input-base",
                        r#type: "text",
                        value: "{source_ip}",
                        placeholder: "例如：10.10.4.21",
                        oninput: move |evt| on_source_ip_change.call(evt.value()),
                    }
                }
                div {
                    label { class: "block text-12 text-ink-tertiary mb-2 zh", "攻击阶段" }
                    select {
                        class: "input-base",
                        value: "{attack_phase}",
                        onchange: move |evt| on_attack_phase_change.call(evt.value()),
                        option { value: "reconnaissance", "reconnaissance" }
                        option { value: "credential_access", "credential_access" }
                        option { value: "lateral_movement", "lateral_movement" }
                        option { value: "execution", "execution" }
                    }
                }
                div {
                    label { class: "block text-12 text-ink-tertiary mb-2 zh", "风险等级" }
                    select {
                        class: "input-base",
                        value: "{risk_level}",
                        onchange: move |evt| on_risk_level_change.call(evt.value()),
                        option { value: "low", "low" }
                        option { value: "medium", "medium" }
                        option { value: "high", "high" }
                    }
                }
                div {
                    label { class: "block text-12 text-ink-tertiary mb-2 zh", "处理状态" }
                    select {
                        class: "input-base",
                        value: "{status}",
                        onchange: move |evt| on_status_change.call(evt.value()),
                        option { value: "open", "open" }
                        option { value: "investigating", "investigating" }
                        option { value: "closed", "closed" }
                    }
                }
                div {
                    label { class: "block text-12 text-ink-tertiary mb-2 zh", "事件摘要" }
                    input {
                        class: "input-base",
                        r#type: "text",
                        value: "{summary}",
                        placeholder: "例如：同一来源多次尝试默认账号登录",
                        oninput: move |evt| on_summary_change.call(evt.value()),
                    }
                }
                button {
                    class: "btn-primary",
                    onclick: move |_| on_submit.call(()),
                    "记录事件"
                }
                if let Some(message) = feedback.as_ref() {
                    p { class: "text-12 text-ink-tertiary zh", "{message}" }
                }
            }
        }
    }
}
