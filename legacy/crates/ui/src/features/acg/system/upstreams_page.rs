use crate::components::{FeedbackBanner, MetricCard};
use crate::features::acg::system::components::{
    AcgUpstreamTargetForm, ManagedAcgUpstreamTargetCard,
};
use crate::features::acg::system::shell::AcgConsoleShell;
use crate::features::acg::system::state::{use_acg_system_store, use_acg_upstream_targets};
use crate::features::acg::system::support::{
    group_acg_upstreams, reset_acg_upstream_form, upstream_host_label,
};
use dioxus::prelude::*;
use std::collections::HashSet;

#[component]
pub fn AcgConsoleUpstreamsPage() -> Element {
    let mut name = use_signal(String::new);
    let mut slug = use_signal(String::new);
    let mut base_url = use_signal(|| "https://service.internal".to_string());
    let mut zone = use_signal(|| "internal".to_string());
    let mut editing_upstream_id = use_signal(|| None::<String>);
    let mut feedback = use_signal(|| None::<String>);
    let feedback_tone = use_signal(|| "success".to_string());
    let store = use_acg_system_store();
    let upstreams = use_acg_upstream_targets()?;
    let items = upstreams.read().clone();
    let latest_slug = items
        .last()
        .map(|upstream| upstream.slug.clone())
        .unwrap_or_else(|| "-".to_string());
    let zone_count = items
        .iter()
        .map(|upstream| upstream.zone.clone())
        .collect::<HashSet<_>>()
        .len();
    let host_count = items
        .iter()
        .map(|upstream| upstream_host_label(&upstream.base_url))
        .collect::<HashSet<_>>()
        .len();
    let grouped_upstreams = group_acg_upstreams(&items);
    let active_editing_id = editing_upstream_id.read().clone();
    let editing_upstream = active_editing_id
        .as_ref()
        .and_then(|id| items.iter().find(|upstream| upstream.id == *id))
        .cloned();
    let is_editing = editing_upstream.is_some();

    rsx! {
        AcgConsoleShell {
            title: "上游目标管理".to_string(),
            summary: "把真实业务目标从入口配置中拆出来，形成可复用、可命名、可持续维护的 upstream target。".to_string(),
            active: "upstreams".to_string(),
            if let Some(message) = feedback.read().clone() {
                FeedbackBanner {
                    tone: feedback_tone.read().clone(),
                    message: message,
                }
            }
            div { class: "service-metrics mb-12",
                MetricCard {
                    label: "上游总数".to_string(),
                    value: items.len().to_string(),
                    note: "当前进程内已登记的 upstream target".to_string(),
                }
                MetricCard {
                    label: "归属区域".to_string(),
                    value: zone_count.to_string(),
                    note: "当前覆盖的网络或合作上下文".to_string(),
                }
                MetricCard {
                    label: "目标主机".to_string(),
                    value: host_count.to_string(),
                    note: "当前被建模的目标边界数量".to_string(),
                }
                MetricCard {
                    label: "最新 slug".to_string(),
                    value: latest_slug.clone(),
                    note: "最近创建的一条上游标识".to_string(),
                }
            }
            div { class: "grid gap-8 lg:grid-cols-[1.1fr_0.9fr]",
                AcgUpstreamTargetForm {
                    is_editing: is_editing,
                    name: name.read().clone(),
                    slug: slug.read().clone(),
                    base_url: base_url.read().clone(),
                    zone: zone.read().clone(),
                    feedback: feedback.read().clone(),
                    on_name_change: move |value| name.set(value),
                    on_slug_change: move |value| slug.set(value),
                    on_base_url_change: move |value| base_url.set(value),
                    on_zone_change: move |value| zone.set(value),
                    on_cancel: move |_| {
                        reset_acg_upstream_form(&mut name, &mut slug, &mut base_url, &mut zone);
                        editing_upstream_id.set(None);
                        feedback.set(None);
                    },
                    on_submit: move |_| {
                        let editing_id_value = editing_upstream_id.read().clone();
                        let name_value = name.read().clone();
                        let slug_value = slug.read().clone();
                        let base_url_value = base_url.read().clone();
                        let zone_value = zone.read().clone();
                        let mut feedback = feedback;
                        let mut feedback_tone = feedback_tone;
                        let mut name = name;
                        let mut slug = slug;
                        let mut base_url = base_url;
                        let mut zone = zone;
                        let mut editing_upstream_id = editing_upstream_id;
                        let store = store;
                        async move {
                            if let Some(edit_id) = editing_id_value {
                                match intuitionlab_api::update_acg_upstream_target(
                                    edit_id.clone(),
                                    name_value,
                                    base_url_value,
                                    zone_value,
                                )
                                .await
                                {
                                    Ok(updated) => {
                                        store.replace_upstream(updated.clone());
                                        feedback_tone.set("success".to_string());
                                        feedback.set(Some(format!(
                                            "已更新上游目标 `{}`。",
                                            updated.slug
                                        )));
                                        reset_acg_upstream_form(
                                            &mut name,
                                            &mut slug,
                                            &mut base_url,
                                            &mut zone,
                                        );
                                        editing_upstream_id.set(None);
                                    }
                                    Err(err) => {
                                        feedback_tone.set("error".to_string());
                                        feedback.set(Some(format!("更新失败：{err}")));
                                    }
                                }
                            } else {
                                match intuitionlab_api::create_acg_upstream_target(
                                    name_value,
                                    slug_value,
                                    base_url_value,
                                    zone_value,
                                )
                                .await
                                {
                                    Ok(created) => {
                                        feedback_tone.set("success".to_string());
                                        feedback.set(Some(format!(
                                            "已创建上游目标 `{}`（slug: {}）。",
                                            created.name, created.slug
                                        )));
                                        reset_acg_upstream_form(
                                            &mut name,
                                            &mut slug,
                                            &mut base_url,
                                            &mut zone,
                                        );
                                        store.append_upstream(created);
                                    }
                                    Err(err) => {
                                        feedback_tone.set("error".to_string());
                                        feedback.set(Some(format!("创建失败：{err}")));
                                    }
                                }
                            }
                        }
                    }
                }

                div { class: "space-y-6",
                    if is_editing {
                        section { class: "surface-panel",
                            h2 { class: "font-mono text-12 tracking-wide uppercase text-ink-secondary mb-6", "编辑提示" }
                            div { class: "space-y-4 text-13 text-ink-secondary zh",
                                p { "当前正在编辑一条 upstream target。保存后会影响所有引用它的配置展示与 Ready 校验链路。" }
                                p { "如果某条 Ready 配置引用的是生产外部入口，上游对象仍然要与该入口共同满足最小可交付约束。" }
                                if let Some(upstream) = editing_upstream.as_ref() {
                                    p { class: "text-12 text-ink-faint",
                                        "当前对象：{upstream.slug} · 区域：{upstream.zone}"
                                    }
                                }
                            }
                        }
                    } else {
                        section { class: "template-panel",
                            h2 { class: "font-mono text-12 tracking-wide uppercase text-ink-secondary mb-6", "常用起点" }
                            div { class: "template-button-group",
                                button {
                                    class: "btn-secondary",
                                    onclick: move |_| {
                                        name.set("用户中心服务集群".to_string());
                                        slug.set("user-center-origin".to_string());
                                        base_url.set("https://user-center.internal".to_string());
                                        zone.set("internal".to_string());
                                    },
                                    "内部服务"
                                }
                                button {
                                    class: "btn-secondary",
                                    onclick: move |_| {
                                        name.set("伙伴开放接口".to_string());
                                        slug.set("partner-api-origin".to_string());
                                        base_url.set("https://partner-api.example.com".to_string());
                                        zone.set("partner".to_string());
                                    },
                                    "合作接口"
                                }
                                button {
                                    class: "btn-secondary",
                                    onclick: move |_| {
                                        name.set("云上业务节点".to_string());
                                        slug.set("cloud-app-origin".to_string());
                                        base_url.set("https://cloud-app.example.com".to_string());
                                        zone.set("public_cloud".to_string());
                                    },
                                    "云上节点"
                                }
                            }
                            p { class: "text-12 text-ink-tertiary zh mt-4",
                                "这些模板帮助你先把目标对象建出来，后续再由配置页去引用，而不是在入口对象里重复手填地址。"
                            }
                        }
                    }

                    section { class: "surface-panel",
                        h2 { class: "font-mono text-12 tracking-wide uppercase text-ink-secondary mb-6", "对象说明" }
                        div { class: "space-y-4 text-13 text-ink-secondary zh",
                            p { "上游目标表达真实系统边界，而不是具体流量代理行为。" }
                            p { "一个 upstream target 可以被多个入口配置复用，这样命名、变更和交接都会更清晰。" }
                            p { "删除前需要确认没有网关配置仍在引用它，否则控制面会产生悬空对象。" }
                        }
                    }
                }
            }

            section { class: "mt-12",
                div { class: "flex items-baseline justify-between mb-6",
                    h2 { class: "font-mono text-12 tracking-wide uppercase text-ink-secondary", "已创建上游" }
                    p { class: "text-12 text-ink-faint", "当前为进程内配置，重启后会重置" }
                }
                if items.is_empty() {
                    div { class: "empty-state-panel zh",
                        "当前还没有 upstream target。先建立一条目标对象，再去配置入口引用关系。"
                    }
                } else {
                    div { class: "grouped-object-list",
                        for (group_title, group_note, upstreams_in_group) in grouped_upstreams.into_iter() {
                            section { class: "object-group-section",
                                div { class: "object-group-head",
                                    h3 { class: "object-group-title zh", "{group_title}" }
                                    p { class: "object-group-note zh", "{group_note}" }
                                }
                                div { class: "space-y-4",
                                    for upstream in upstreams_in_group.into_iter() {
                                        ManagedAcgUpstreamTargetCard {
                                            upstream: upstream.clone(),
                                            is_editing: active_editing_id.as_ref().map(|id| id == &upstream.id).unwrap_or(false),
                                            on_edit: move |selected_upstream: intuitionlab_api::AcgUpstreamTargetDto| {
                                                editing_upstream_id.set(Some(selected_upstream.id.clone()));
                                                name.set(selected_upstream.name.clone());
                                                slug.set(selected_upstream.slug.clone());
                                                base_url.set(selected_upstream.base_url.clone());
                                                zone.set(selected_upstream.zone.clone());
                                                feedback.set(None);
                                            },
                                            on_remove: move |id: String| {
                                                let store = store;
                                                let mut name = name;
                                                let mut slug = slug;
                                                let mut base_url = base_url;
                                                let mut zone = zone;
                                                let mut editing_upstream_id = editing_upstream_id;
                                                let mut feedback = feedback;
                                                let mut feedback_tone = feedback_tone;
                                                async move {
                                                    match intuitionlab_api::delete_acg_upstream_target(id.clone()).await {
                                                        Ok(_) => {
                                                            store.remove_upstream(&id);
                                                            let should_reset_form = editing_upstream_id
                                                                .read()
                                                                .as_ref()
                                                                .map(|current| current == &id)
                                                                .unwrap_or(false);
                                                            if should_reset_form {
                                                                reset_acg_upstream_form(
                                                                    &mut name,
                                                                    &mut slug,
                                                                    &mut base_url,
                                                                    &mut zone,
                                                                );
                                                                editing_upstream_id.set(None);
                                                            }
                                                            feedback_tone.set("success".to_string());
                                                            feedback.set(Some(format!("已删除上游目标 `{id}`。")));
                                                        }
                                                        Err(err) => {
                                                            feedback_tone.set("error".to_string());
                                                            feedback.set(Some(format!("删除失败：{err}")));
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
