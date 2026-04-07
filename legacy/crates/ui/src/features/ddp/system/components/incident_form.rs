use dioxus::prelude::*;

#[component]
pub fn DdpIncidentForm(
    event_id: String,
    title: String,
    status: String,
    verdict: String,
    summary: String,
    feedback: Option<String>,
    on_event_id_change: EventHandler<String>,
    on_title_change: EventHandler<String>,
    on_status_change: EventHandler<String>,
    on_verdict_change: EventHandler<String>,
    on_summary_change: EventHandler<String>,
    on_submit: EventHandler<()>,
) -> Element {
    rsx! {
        section { class: "surface-panel",
            h2 { class: "font-mono text-12 tracking-wide uppercase text-ink-secondary mb-6", "加入处置队列" }
            div { class: "space-y-4",
                div {
                    label { class: "block text-12 text-ink-tertiary mb-2 zh", "关联事件 ID" }
                    input {
                        class: "input-base",
                        r#type: "text",
                        value: "{event_id}",
                        placeholder: "例如：smoke-decoy-1770000000",
                        oninput: move |evt| on_event_id_change.call(evt.value()),
                    }
                }
                div {
                    label { class: "block text-12 text-ink-tertiary mb-2 zh", "处置标题" }
                    input {
                        class: "input-base",
                        r#type: "text",
                        value: "{title}",
                        placeholder: "例如：跟进登录门户探测事件",
                        oninput: move |evt| on_title_change.call(evt.value()),
                    }
                }
                div {
                    label { class: "block text-12 text-ink-tertiary mb-2 zh", "队列状态" }
                    select {
                        class: "input-base",
                        value: "{status}",
                        onchange: move |evt| on_status_change.call(evt.value()),
                        option { value: "new", "new" }
                        option { value: "triaging", "triaging" }
                        option { value: "resolved", "resolved" }
                    }
                }
                div {
                    label { class: "block text-12 text-ink-tertiary mb-2 zh", "研判结论" }
                    select {
                        class: "input-base",
                        value: "{verdict}",
                        onchange: move |evt| on_verdict_change.call(evt.value()),
                        option { value: "unknown", "unknown" }
                        option { value: "malicious", "malicious" }
                        option { value: "benign", "benign" }
                    }
                }
                div {
                    label { class: "block text-12 text-ink-tertiary mb-2 zh", "处置摘要" }
                    input {
                        class: "input-base",
                        r#type: "text",
                        value: "{summary}",
                        placeholder: "例如：已进入初步研判，怀疑为横向探测前置行为",
                        oninput: move |evt| on_summary_change.call(evt.value()),
                    }
                }
                button {
                    class: "btn-primary",
                    onclick: move |_| on_submit.call(()),
                    "加入队列"
                }
                if let Some(message) = feedback.as_ref() {
                    p { class: "text-12 text-ink-tertiary zh", "{message}" }
                }
            }
        }
    }
}
