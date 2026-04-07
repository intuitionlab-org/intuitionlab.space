use crate::components::{FeedbackBanner, MetricCard};
use crate::features::ddp::system::components::{DdpEventForm, DdpEventList};
use crate::features::ddp::system::shell::DdpConsoleShell;
use crate::features::ddp::system::state::{use_ddp_events, use_ddp_system_store};
use crate::features::ddp::system::support::{group_ddp_events, reset_ddp_event_form};
use dioxus::prelude::*;

#[component]
pub fn DdpConsoleEventsPage() -> Element {
    let mut asset_entry_slug = use_signal(String::new);
    let mut title = use_signal(String::new);
    let mut source_ip = use_signal(|| "10.10.4.21".to_string());
    let mut attack_phase = use_signal(|| "reconnaissance".to_string());
    let mut risk_level = use_signal(|| "medium".to_string());
    let mut status = use_signal(|| "open".to_string());
    let mut summary = use_signal(String::new);
    let feedback = use_signal(|| None::<String>);
    let feedback_tone = use_signal(|| "success".to_string());
    let store = use_ddp_system_store();
    let events = use_ddp_events()?;
    let items = events.read().clone();
    let open_count = items.iter().filter(|event| event.status == "open").count();
    let high_risk_count = items
        .iter()
        .filter(|event| event.risk_level == "high")
        .count();
    let grouped_events = group_ddp_events(&items);

    rsx! {
        DdpConsoleShell {
            title: "交互事件".to_string(),
            summary: "这里开始形成 DDP 的最小观察闭环：资源被触发后，事件如何被记录、归类和处理。".to_string(),
            active: "events".to_string(),
            if let Some(message) = feedback.read().clone() {
                FeedbackBanner {
                    tone: feedback_tone.read().clone(),
                    message: message,
                }
            }
            div { class: "service-metrics mb-12",
                MetricCard {
                    label: "事件总数".to_string(),
                    value: items.len().to_string(),
                    note: "当前记录的 DDP 交互事件".to_string(),
                }
                MetricCard {
                    label: "Open".to_string(),
                    value: open_count.to_string(),
                    note: "当前仍待处理的事件数量".to_string(),
                }
                MetricCard {
                    label: "High".to_string(),
                    value: high_risk_count.to_string(),
                    note: "当前高风险事件数量".to_string(),
                }
            }
            div { class: "grid gap-8 lg:grid-cols-[1.1fr_0.9fr]",
                DdpEventForm {
                    asset_entry_slug: asset_entry_slug.read().clone(),
                    title: title.read().clone(),
                    source_ip: source_ip.read().clone(),
                    attack_phase: attack_phase.read().clone(),
                    risk_level: risk_level.read().clone(),
                    status: status.read().clone(),
                    summary: summary.read().clone(),
                    feedback: feedback.read().clone(),
                    on_asset_entry_slug_change: move |value| asset_entry_slug.set(value),
                    on_title_change: move |value| title.set(value),
                    on_source_ip_change: move |value| source_ip.set(value),
                    on_attack_phase_change: move |value| attack_phase.set(value),
                    on_risk_level_change: move |value| risk_level.set(value),
                    on_status_change: move |value| status.set(value),
                    on_summary_change: move |value| summary.set(value),
                    on_submit: move |_| {
                        let asset_entry_slug_value = asset_entry_slug.read().clone();
                        let title_value = title.read().clone();
                        let source_ip_value = source_ip.read().clone();
                        let attack_phase_value = attack_phase.read().clone();
                        let risk_level_value = risk_level.read().clone();
                        let status_value = status.read().clone();
                        let summary_value = summary.read().clone();
                        let mut feedback = feedback;
                        let mut feedback_tone = feedback_tone;
                        let mut asset_entry_slug = asset_entry_slug;
                        let mut title = title;
                        let mut source_ip = source_ip;
                        let mut attack_phase = attack_phase;
                        let mut risk_level = risk_level;
                        let mut status = status;
                        let mut summary = summary;
                        let store = store;
                        async move {
                            match intuitionlab_api::create_ddp_event(
                                asset_entry_slug_value,
                                title_value,
                                source_ip_value,
                                attack_phase_value,
                                risk_level_value,
                                status_value,
                                summary_value,
                            )
                            .await
                            {
                                Ok(created) => {
                                    feedback_tone.set("success".to_string());
                                    feedback.set(Some(format!(
                                        "已记录事件 `{}`（关联资源：{}）。",
                                        created.title, created.asset_entry_slug
                                    )));
                                    reset_ddp_event_form(
                                        &mut asset_entry_slug,
                                        &mut title,
                                        &mut source_ip,
                                        &mut attack_phase,
                                        &mut risk_level,
                                        &mut status,
                                        &mut summary,
                                    );
                                    store.append_event(created);
                                }
                                Err(err) => {
                                    feedback_tone.set("error".to_string());
                                    feedback.set(Some(format!("记录失败：{err}")));
                                }
                            }
                        }
                    }
                }

                section { class: "surface-panel",
                    h2 { class: "font-mono text-12 tracking-wide uppercase text-ink-secondary mb-6", "事件说明" }
                    div { class: "space-y-4 text-13 text-ink-secondary zh",
                        p { "1. 事件必须关联到已存在的 DDP 资源，而不是漂在系统里。" }
                        p { "2. 攻击阶段帮助运营人员快速判断这是探测、凭证尝试还是横向移动。" }
                        p { "3. 风险等级和处理状态一起构成最小运营闭环。" }
                    }
                }
            }

            section { class: "mt-12",
                div { class: "flex items-baseline justify-between mb-6",
                    h2 { class: "font-mono text-12 tracking-wide uppercase text-ink-secondary", "事件列表" }
                    p { class: "text-12 text-ink-faint", "当前为进程内记录，重启后会重置" }
                }
                DdpEventList {
                    groups: grouped_events,
                    on_remove: move |id: String| {
                        let store = store;
                        let mut feedback = feedback;
                        let mut feedback_tone = feedback_tone;
                        async move {
                            match intuitionlab_api::delete_ddp_event(id.clone()).await {
                                Ok(_) => {
                                    store.remove_event(&id);
                                    feedback_tone.set("success".to_string());
                                    feedback.set(Some(format!("已删除事件 `{id}`。")));
                                }
                                Err(err) => {
                                    feedback_tone.set("error".to_string());
                                    feedback.set(Some(format!("删除失败：{err}")));
                                }
                            }
                        }
                    },
                    empty_message: "当前还没有事件记录。先关联一条资源并记录第一条交互事件。".to_string(),
                }
            }
        }
    }
}
