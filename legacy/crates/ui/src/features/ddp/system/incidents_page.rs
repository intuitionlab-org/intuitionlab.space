use crate::components::{FeedbackBanner, MetricCard};
use crate::features::ddp::system::components::{DdpIncidentForm, DdpIncidentList};
use crate::features::ddp::system::shell::DdpConsoleShell;
use crate::features::ddp::system::state::{use_ddp_incidents, use_ddp_system_store};
use crate::features::ddp::system::support::{group_ddp_incidents, reset_ddp_incident_form};
use dioxus::prelude::*;

#[component]
pub fn DdpConsoleIncidentsPage() -> Element {
    let mut event_id = use_signal(String::new);
    let mut title = use_signal(String::new);
    let mut status = use_signal(|| "new".to_string());
    let mut verdict = use_signal(|| "unknown".to_string());
    let mut summary = use_signal(String::new);
    let feedback = use_signal(|| None::<String>);
    let feedback_tone = use_signal(|| "success".to_string());
    let store = use_ddp_system_store();
    let incidents = use_ddp_incidents()?;
    let items = incidents.read().clone();
    let new_count = items
        .iter()
        .filter(|incident| incident.status == "new")
        .count();
    let malicious_count = items
        .iter()
        .filter(|incident| incident.verdict == "malicious")
        .count();
    let groups = group_ddp_incidents(&items);

    rsx! {
        DdpConsoleShell {
            title: "处置队列".to_string(),
            summary: "这里把事件推进到最小研判闭环：哪些需要跟进、哪些在处理中、哪些已经形成结论。".to_string(),
            active: "incidents".to_string(),
            if let Some(message) = feedback.read().clone() {
                FeedbackBanner {
                    tone: feedback_tone.read().clone(),
                    message: message,
                }
            }
            div { class: "service-metrics mb-12",
                MetricCard {
                    label: "队列总数".to_string(),
                    value: items.len().to_string(),
                    note: "当前进入处置队列的工作项".to_string(),
                }
                MetricCard {
                    label: "New".to_string(),
                    value: new_count.to_string(),
                    note: "当前待分拣的处置项".to_string(),
                }
                MetricCard {
                    label: "Malicious".to_string(),
                    value: malicious_count.to_string(),
                    note: "当前已判恶意的处置项".to_string(),
                }
            }
            div { class: "grid gap-8 lg:grid-cols-[1.1fr_0.9fr]",
                DdpIncidentForm {
                    event_id: event_id.read().clone(),
                    title: title.read().clone(),
                    status: status.read().clone(),
                    verdict: verdict.read().clone(),
                    summary: summary.read().clone(),
                    feedback: feedback.read().clone(),
                    on_event_id_change: move |value| event_id.set(value),
                    on_title_change: move |value| title.set(value),
                    on_status_change: move |value| status.set(value),
                    on_verdict_change: move |value| verdict.set(value),
                    on_summary_change: move |value| summary.set(value),
                    on_submit: move |_| {
                        let event_id_value = event_id.read().clone();
                        let title_value = title.read().clone();
                        let status_value = status.read().clone();
                        let verdict_value = verdict.read().clone();
                        let summary_value = summary.read().clone();
                        let mut feedback = feedback;
                        let mut feedback_tone = feedback_tone;
                        let mut event_id = event_id;
                        let mut title = title;
                        let mut status = status;
                        let mut verdict = verdict;
                        let mut summary = summary;
                        let store = store;
                        async move {
                            match intuitionlab_api::create_ddp_incident(
                                event_id_value,
                                title_value,
                                status_value,
                                verdict_value,
                                summary_value,
                            )
                            .await
                            {
                                Ok(created) => {
                                    feedback_tone.set("success".to_string());
                                    feedback.set(Some(format!(
                                        "已加入处置队列 `{}`（关联事件：{}）。",
                                        created.title, created.event_id
                                    )));
                                    reset_ddp_incident_form(
                                        &mut event_id,
                                        &mut title,
                                        &mut status,
                                        &mut verdict,
                                        &mut summary,
                                    );
                                    store.append_incident(created);
                                }
                                Err(err) => {
                                    feedback_tone.set("error".to_string());
                                    feedback.set(Some(format!("加入队列失败：{err}")));
                                }
                            }
                        }
                    }
                }

                section { class: "surface-panel",
                    h2 { class: "font-mono text-12 tracking-wide uppercase text-ink-secondary mb-6", "队列说明" }
                    div { class: "space-y-4 text-13 text-ink-secondary zh",
                        p { "1. 队列项必须引用已存在事件，这保证所有处置都能回到可观察对象。" }
                        p { "2. `New` 表示待分拣，`Triaging` 表示研判中，`Resolved` 表示已完成处理。" }
                        p { "3. 结论先用 Unknown / Malicious / Benign 三态，保持 MVP 简洁。" }
                    }
                }
            }

            section { class: "mt-12",
                div { class: "flex items-baseline justify-between mb-6",
                    h2 { class: "font-mono text-12 tracking-wide uppercase text-ink-secondary", "处置列表" }
                    p { class: "text-12 text-ink-faint", "当前为进程内记录，重启后会重置" }
                }
                DdpIncidentList {
                    groups: groups,
                    on_remove: move |id: String| {
                        let store = store;
                        let mut feedback = feedback;
                        let mut feedback_tone = feedback_tone;
                        async move {
                            match intuitionlab_api::delete_ddp_incident(id.clone()).await {
                                Ok(_) => {
                                    store.remove_incident(&id);
                                    feedback_tone.set("success".to_string());
                                    feedback.set(Some(format!("已删除处置项 `{id}`。")));
                                }
                                Err(err) => {
                                    feedback_tone.set("error".to_string());
                                    feedback.set(Some(format!("删除失败：{err}")));
                                }
                            }
                        }
                    },
                    empty_message: "当前还没有处置队列项。先从一条事件开始进入最小研判流程。".to_string(),
                }
            }
        }
    }
}
