use crate::components::{FeedbackBanner, MetricCard};
use crate::features::acg::system::components::{AcgCreateForm, ManagedAcgConfigCard};
use crate::features::acg::system::shell::AcgConsoleShell;
use crate::features::acg::system::state::{
    use_acg_configs, use_acg_system_store, use_acg_upstream_targets,
};
use crate::features::acg::system::support::{group_acg_configs, reset_acg_config_form};
use crate::route::Route;
use dioxus::prelude::*;
use std::collections::HashSet;

#[component]
pub fn AcgConsoleConfigsPage() -> Element {
    let mut name = use_signal(String::new);
    let mut slug = use_signal(String::new);
    let mut host = use_signal(String::new);
    let mut upstream_id = use_signal(String::new);
    let mut certificate_ref = use_signal(String::new);
    let mut environment = use_signal(|| "production".to_string());
    let mut path_mode = use_signal(|| "strip_prefix".to_string());
    let mut status = use_signal(|| "draft".to_string());
    let mut editing_config_id = use_signal(|| None::<String>);
    let mut feedback = use_signal(|| None::<String>);
    let feedback_tone = use_signal(|| "success".to_string());
    let store = use_acg_system_store();
    let acg_configs = use_acg_configs()?;
    let acg_upstreams = use_acg_upstream_targets()?;
    let items = acg_configs.read().clone();
    let upstream_targets = acg_upstreams.read().clone();
    let latest_slug = items
        .last()
        .map(|config| config.slug.clone())
        .unwrap_or_else(|| "-".to_string());
    let upstream_count = items
        .iter()
        .map(|config| config.upstream_id.clone())
        .collect::<HashSet<_>>()
        .len();
    let grouped_configs = group_acg_configs(&items);
    let active_editing_id = editing_config_id.read().clone();
    let editing_config = active_editing_id
        .as_ref()
        .and_then(|id| items.iter().find(|config| config.id == *id))
        .cloned();
    let is_editing = editing_config.is_some();
    let form_status = editing_config
        .as_ref()
        .map(|config| config.status.clone())
        .unwrap_or_else(|| status.read().clone());
    let submit_disabled = upstream_targets.is_empty();

    rsx! {
        AcgConsoleShell {
            title: "控制网关配置".to_string(),
            summary: "维护入口对象对 upstream target 的引用关系、证书绑定和路径策略。".to_string(),
            active: "configs".to_string(),
            if let Some(message) = feedback.read().clone() {
                FeedbackBanner {
                    tone: feedback_tone.read().clone(),
                    message: message,
                }
            }
            div { class: "service-metrics mb-12",
                MetricCard {
                    label: "配置总数".to_string(),
                    value: items.len().to_string(),
                    note: "当前进程内已登记的 ACG 配置".to_string(),
                }
                MetricCard {
                    label: "上游引用".to_string(),
                    value: upstream_count.to_string(),
                    note: "当前配置实际引用的 upstream target 数量".to_string(),
                }
                MetricCard {
                    label: "可选上游".to_string(),
                    value: upstream_targets.len().to_string(),
                    note: "当前控制台可供配置复用的 upstream target".to_string(),
                }
                MetricCard {
                    label: "最新 slug".to_string(),
                    value: latest_slug.clone(),
                    note: "最近创建的一条接入标识".to_string(),
                }
            }
            div { class: "grid gap-8 lg:grid-cols-[1.1fr_0.9fr]",
                AcgCreateForm {
                    is_editing: is_editing,
                    name: name.read().clone(),
                    slug: slug.read().clone(),
                    host: host.read().clone(),
                    upstream_id: upstream_id.read().clone(),
                    upstream_options: upstream_targets.clone(),
                    certificate_ref: certificate_ref.read().clone(),
                    environment: environment.read().clone(),
                    path_mode: path_mode.read().clone(),
                    status: form_status,
                    submit_disabled: submit_disabled,
                    feedback: feedback.read().clone(),
                    on_name_change: move |value| name.set(value),
                    on_slug_change: move |value| slug.set(value),
                    on_host_change: move |value| host.set(value),
                    on_upstream_change: move |value| upstream_id.set(value),
                    on_certificate_ref_change: move |value| certificate_ref.set(value),
                    on_environment_change: move |value| environment.set(value),
                    on_path_mode_change: move |value| path_mode.set(value),
                    on_status_change: move |value| status.set(value),
                    on_cancel: move |_| {
                        reset_acg_config_form(
                            &mut name,
                            &mut slug,
                            &mut host,
                            &mut upstream_id,
                            &mut certificate_ref,
                            &mut environment,
                            &mut path_mode,
                            &mut status,
                        );
                        editing_config_id.set(None);
                        feedback.set(None);
                    },
                    on_submit: move |_| {
                        let editing_id_value = editing_config_id.read().clone();
                        let name_value = name.read().clone();
                        let slug_value = slug.read().clone();
                        let host_value = host.read().clone();
                        let upstream_id_value = upstream_id.read().clone();
                        let certificate_ref_value = certificate_ref.read().clone();
                        let environment_value = environment.read().clone();
                        let path_mode_value = path_mode.read().clone();
                        let status_value = status.read().clone();
                        let mut feedback = feedback;
                        let mut feedback_tone = feedback_tone;
                        let mut name = name;
                        let mut slug = slug;
                        let mut host = host;
                        let mut upstream_id = upstream_id;
                        let mut certificate_ref = certificate_ref;
                        let mut environment = environment;
                        let mut path_mode = path_mode;
                        let mut status = status;
                        let mut editing_config_id = editing_config_id;
                        let store = store;
                        async move {
                            if let Some(edit_id) = editing_id_value {
                                match intuitionlab_api::update_acg_config(
                                    edit_id.clone(),
                                    name_value,
                                    host_value,
                                    upstream_id_value,
                                    Some(certificate_ref_value),
                                    environment_value,
                                    path_mode_value,
                                )
                                .await
                                {
                                    Ok(updated) => {
                                        store.replace_config(updated.clone());
                                        feedback_tone.set("success".to_string());
                                        feedback.set(Some(format!(
                                            "已更新网关配置 `{}`。",
                                            updated.slug
                                        )));
                                        reset_acg_config_form(
                                            &mut name,
                                            &mut slug,
                                            &mut host,
                                            &mut upstream_id,
                                            &mut certificate_ref,
                                            &mut environment,
                                            &mut path_mode,
                                            &mut status,
                                        );
                                        editing_config_id.set(None);
                                    }
                                    Err(err) => {
                                        feedback_tone.set("error".to_string());
                                        feedback.set(Some(format!("更新失败：{err}")));
                                    }
                                }
                            } else {
                                match intuitionlab_api::create_acg_config(
                                    name_value,
                                    slug_value,
                                    host_value,
                                    upstream_id_value,
                                    Some(certificate_ref_value),
                                    environment_value,
                                    path_mode_value,
                                    Some(status_value),
                                )
                                .await
                                {
                                    Ok(created) => {
                                        feedback_tone.set("success".to_string());
                                        feedback.set(Some(format!(
                                            "已创建网关配置 `{}`（slug: {}）。",
                                            created.name, created.slug
                                        )));
                                        reset_acg_config_form(
                                            &mut name,
                                            &mut slug,
                                            &mut host,
                                            &mut upstream_id,
                                            &mut certificate_ref,
                                            &mut environment,
                                            &mut path_mode,
                                            &mut status,
                                        );
                                        store.append_config(created);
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
                    if upstream_targets.is_empty() {
                        section { class: "surface-panel",
                            h2 { class: "font-mono text-12 tracking-wide uppercase text-ink-secondary mb-6", "先建立上游对象" }
                            div { class: "space-y-4 text-13 text-ink-secondary zh",
                                p { "当前还没有任何 upstream target，因此配置页不会继续让你直接手填目标地址。" }
                                p { "先去上游页建立真实业务目标，再回来让入口对象引用它，这样控制面才有清晰的对象边界。" }
                                Link {
                                    to: Route::ConsoleAcgUpstreams {},
                                    class: "service-link-primary zh inline-flex",
                                    "前往上游页 →"
                                }
                            }
                        }
                    } else if is_editing {
                        section { class: "surface-panel",
                            h2 { class: "font-mono text-12 tracking-wide uppercase text-ink-secondary mb-6", "编辑提示" }
                            div { class: "space-y-4 text-13 text-ink-secondary zh",
                                p { "当前正在编辑一条已存在的 ACG 配置。提交后会原位更新对象，而不是新建记录。" }
                                p { "Slug 在本轮保持稳定，状态切换仍通过对象卡片上的发布动作完成。" }
                                if let Some(config) = editing_config.as_ref() {
                                    p { class: "text-12 text-ink-faint",
                                        "当前对象：{config.slug} · 上游：{config.upstream_name} · 状态：{config.status}"
                                    }
                                }
                            }
                        }
                    } else {
                        section { class: "surface-panel",
                            h2 { class: "font-mono text-12 tracking-wide uppercase text-ink-secondary mb-6", "配置说明" }
                            div { class: "space-y-4 text-13 text-ink-secondary zh",
                                p { "入口对象负责 host、certificate、release 语义，上游目标负责真实业务边界。" }
                                p { "如果多个入口最终指向同一业务系统，应优先复用 upstream target，而不是重复录入地址。" }
                                p { "证书绑定仍然作用于入口对象；upstream target 只是被引用的目标边界。" }
                            }
                        }
                    }
                }
            }

            section { class: "mt-12",
                div { class: "flex items-baseline justify-between mb-6",
                    h2 { class: "font-mono text-12 tracking-wide uppercase text-ink-secondary", "已创建网关" }
                    p { class: "text-12 text-ink-faint", "当前为进程内配置，重启后会重置" }
                }
                if items.is_empty() {
                    div { class: "empty-state-panel zh",
                        if upstream_targets.is_empty() {
                            "当前还没有 upstream target。先建立目标对象，再继续创建网关配置。"
                        } else {
                            "当前还没有网关配置。先创建一条配置，供真实网关系统读取和执行。"
                        }
                    }
                } else {
                    div { class: "grouped-object-list",
                        for (group_title, group_note, configs) in grouped_configs.into_iter() {
                            section { class: "object-group-section",
                                div { class: "object-group-head",
                                    h3 { class: "object-group-title zh", "{group_title}" }
                                    p { class: "object-group-note zh", "{group_note}" }
                                }
                                div { class: "space-y-4",
                                    for config in configs.into_iter() {
                                        ManagedAcgConfigCard {
                                            config: config.clone(),
                                            is_editing: active_editing_id.as_ref().map(|id| id == &config.id).unwrap_or(false),
                                            on_edit: move |selected_config: intuitionlab_api::AcgConfigDto| {
                                                editing_config_id.set(Some(selected_config.id.clone()));
                                                name.set(selected_config.name.clone());
                                                slug.set(selected_config.slug.clone());
                                                host.set(selected_config.host.clone());
                                                upstream_id.set(selected_config.upstream_id.clone());
                                                certificate_ref.set(selected_config.certificate_ref.clone().unwrap_or_default());
                                                environment.set(selected_config.environment.clone());
                                                path_mode.set(selected_config.path_mode.clone());
                                                feedback.set(None);
                                            },
                                            on_remove: move |id: String| {
                                                let store = store;
                                                let mut name = name;
                                                let mut slug = slug;
                                                let mut host = host;
                                                let mut upstream_id = upstream_id;
                                                let mut certificate_ref = certificate_ref;
                                                let mut environment = environment;
                                                let mut path_mode = path_mode;
                                                let mut status = status;
                                                let mut editing_config_id = editing_config_id;
                                                let mut feedback = feedback;
                                                let mut feedback_tone = feedback_tone;
                                                async move {
                                                    match intuitionlab_api::delete_acg_config(id.clone()).await {
                                                        Ok(_) => {
                                                            store.remove_config(&id);
                                                            let should_reset_form = editing_config_id
                                                                .read()
                                                                .as_ref()
                                                                .map(|current| current == &id)
                                                                .unwrap_or(false);
                                                            if should_reset_form {
                                                                reset_acg_config_form(
                                                                    &mut name,
                                                                    &mut slug,
                                                                    &mut host,
                                                                    &mut upstream_id,
                                                                    &mut certificate_ref,
                                                                    &mut environment,
                                                                    &mut path_mode,
                                                                    &mut status,
                                                                );
                                                                editing_config_id.set(None);
                                                            }
                                                            feedback_tone.set("success".to_string());
                                                            feedback.set(Some(format!("已删除网关配置 `{id}`。")));
                                                        }
                                                        Err(err) => {
                                                            feedback_tone.set("error".to_string());
                                                            feedback.set(Some(format!("删除失败：{err}")));
                                                        }
                                                    }
                                                }
                                            },
                                            on_status_change: move |(id, target_status): (String, String)| {
                                                let store = store;
                                                let mut feedback = feedback;
                                                let mut feedback_tone = feedback_tone;
                                                async move {
                                                    match intuitionlab_api::transition_acg_config_status(id.clone(), target_status.clone()).await {
                                                        Ok(updated) => {
                                                            store.replace_config(updated.clone());
                                                            feedback_tone.set("success".to_string());
                                                            feedback.set(Some(format!(
                                                                "已将配置 `{}` 更新为 `{}`。",
                                                                updated.slug, updated.status
                                                            )));
                                                        }
                                                        Err(err) => {
                                                            feedback_tone.set("error".to_string());
                                                            feedback.set(Some(format!("状态变更失败：{err}")));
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
