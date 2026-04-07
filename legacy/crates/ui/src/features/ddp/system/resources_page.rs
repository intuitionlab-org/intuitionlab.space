use crate::components::{FeedbackBanner, MetricCard};
use crate::features::ddp::system::components::{DdpResourceForm, ManagedDdpResourceCard};
use crate::features::ddp::system::shell::DdpConsoleShell;
use crate::features::ddp::system::state::{use_ddp_resources, use_ddp_system_store};
use crate::features::ddp::system::support::{
    group_ddp_resources, parse_tags_input, reset_ddp_resource_form,
};
use dioxus::prelude::*;
use std::collections::HashSet;

#[component]
pub fn DdpConsoleResourcesPage() -> Element {
    let mut name = use_signal(String::new);
    let mut protocol = use_signal(|| "http".to_string());
    let mut entry_slug = use_signal(String::new);
    let mut response_profile = use_signal(|| "credential-harvest".to_string());
    let mut deployment_zone = use_signal(|| "internet_edge".to_string());
    let mut status = use_signal(|| "draft".to_string());
    let mut tags = use_signal(String::new);
    let feedback = use_signal(|| None::<String>);
    let feedback_tone = use_signal(|| "success".to_string());
    let store = use_ddp_system_store();
    let resources = use_ddp_resources()?;
    let items = resources.read().clone();
    let latest_slug = items
        .last()
        .map(|resource| resource.entry_slug.clone())
        .unwrap_or_else(|| "-".to_string());
    let protocol_count = items
        .iter()
        .map(|resource| resource.protocol.clone())
        .collect::<HashSet<_>>()
        .len();
    let zone_count = items
        .iter()
        .map(|resource| resource.deployment_zone.clone())
        .collect::<HashSet<_>>()
        .len();
    let grouped_resources = group_ddp_resources(&items);

    rsx! {
        DdpConsoleShell {
            title: "欺骗资源池".to_string(),
            summary: "这里用于维护欺骗资源池配置，并逐步长成真正的多页控制子系统。".to_string(),
            active: "resources".to_string(),
            if let Some(message) = feedback.read().clone() {
                FeedbackBanner {
                    tone: feedback_tone.read().clone(),
                    message: message,
                }
            }
            div { class: "service-metrics mb-12",
                MetricCard {
                    label: "资源总数".to_string(),
                    value: items.len().to_string(),
                    note: "当前进程内已登记的 DDP 资源".to_string(),
                }
                MetricCard {
                    label: "协议类型".to_string(),
                    value: protocol_count.to_string(),
                    note: "当前资源池覆盖的协议种类".to_string(),
                }
                MetricCard {
                    label: "部署区域".to_string(),
                    value: zone_count.to_string(),
                    note: "当前资源覆盖的部署上下文".to_string(),
                }
                MetricCard {
                    label: "最新标识".to_string(),
                    value: latest_slug.clone(),
                    note: "最近创建的一条接入标识".to_string(),
                }
            }
            div { class: "grid gap-8 lg:grid-cols-[1.1fr_0.9fr]",
                DdpResourceForm {
                    name: name.read().clone(),
                    protocol: protocol.read().clone(),
                    entry_slug: entry_slug.read().clone(),
                    response_profile: response_profile.read().clone(),
                    deployment_zone: deployment_zone.read().clone(),
                    status: status.read().clone(),
                    tags: tags.read().clone(),
                    feedback: feedback.read().clone(),
                    on_name_change: move |value| name.set(value),
                    on_protocol_change: move |value| protocol.set(value),
                    on_entry_slug_change: move |value| entry_slug.set(value),
                    on_response_profile_change: move |value| response_profile.set(value),
                    on_deployment_zone_change: move |value| deployment_zone.set(value),
                    on_status_change: move |value| status.set(value),
                    on_tags_change: move |value| tags.set(value),
                    on_submit: move |_| {
                        let name_value = name.read().clone();
                        let protocol_value = protocol.read().clone();
                        let entry_slug_value = entry_slug.read().clone();
                        let response_profile_value = response_profile.read().clone();
                        let deployment_zone_value = deployment_zone.read().clone();
                        let status_value = status.read().clone();
                        let tags_value = tags.read().clone();
                        let mut feedback = feedback;
                        let mut feedback_tone = feedback_tone;
                        let mut name = name;
                        let mut entry_slug = entry_slug;
                        let mut response_profile = response_profile;
                        let mut deployment_zone = deployment_zone;
                        let mut status = status;
                        let mut tags = tags;
                        let store = store;
                        async move {
                            match intuitionlab_api::create_ddp_resource(
                                name_value,
                                protocol_value,
                                entry_slug_value,
                                response_profile_value,
                                deployment_zone_value,
                                Some(status_value),
                                parse_tags_input(&tags_value),
                            )
                            .await
                            {
                                Ok(created) => {
                                    feedback_tone.set("success".to_string());
                                    feedback.set(Some(format!(
                                        "已创建欺骗资源 `{}`（slug: {}）。",
                                        created.name, created.entry_slug
                                    )));
                                    reset_ddp_resource_form(
                                        &mut name,
                                        &mut entry_slug,
                                        &mut response_profile,
                                        &mut deployment_zone,
                                        &mut status,
                                        &mut tags,
                                    );
                                    store.append_resource(created);
                                }
                                Err(err) => {
                                    feedback_tone.set("error".to_string());
                                    feedback.set(Some(format!("创建失败：{err}")));
                                }
                            }
                        }
                    }
                }

                div { class: "space-y-6",
                    section { class: "template-panel",
                        h2 { class: "font-mono text-12 tracking-wide uppercase text-ink-secondary mb-6", "常用原型" }
                        div { class: "template-button-group",
                            button {
                                class: "btn-secondary",
                                onclick: move |_| {
                                    name.set("登录门户镜像".to_string());
                                    protocol.set("http".to_string());
                                    entry_slug.set("portal-login".to_string());
                                    response_profile.set("credential-harvest".to_string());
                                    deployment_zone.set("internet_edge".to_string());
                                    status.set("active".to_string());
                                    tags.set("phishing, edge".to_string());
                                },
                                "登录门户"
                            }
                            button {
                                class: "btn-secondary",
                                onclick: move |_| {
                                    name.set("共享文件节点".to_string());
                                    protocol.set("smb".to_string());
                                    entry_slug.set("shared-drive".to_string());
                                    response_profile.set("document-bait".to_string());
                                    deployment_zone.set("intranet".to_string());
                                    status.set("draft".to_string());
                                    tags.set("lateral-move, files".to_string());
                                },
                                "文件共享"
                            }
                            button {
                                class: "btn-secondary",
                                onclick: move |_| {
                                    name.set("运维 SSH 入口".to_string());
                                    protocol.set("ssh".to_string());
                                    entry_slug.set("ops-ssh".to_string());
                                    response_profile.set("credential-challenge".to_string());
                                    deployment_zone.set("datacenter".to_string());
                                    status.set("active".to_string());
                                    tags.set("ops, credential".to_string());
                                },
                                "SSH 入口"
                            }
                        }
                        p { class: "text-12 text-ink-tertiary zh mt-4",
                            "这些原型只帮助你快速建立第一批资源对象，后续仍应根据场景补齐标签、分组和分析关联。"
                        }
                    }

                    section { class: "surface-panel",
                        h2 { class: "font-mono text-12 tracking-wide uppercase text-ink-secondary mb-6", "资源说明" }
                        ul { class: "space-y-4 text-13 text-ink-secondary zh",
                            li { "1. 协议定义资源暴露的表面类型。" }
                            li { "2. 接入标识用于真实系统中的资源定位。" }
                            li { "3. 响应画像描述资源的诱捕与交互风格。" }
                            li { "4. 后续可继续加入运行状态、标签、分组和分析关联。" }
                        }
                    }
                }
            }

            section { class: "mt-12",
                div { class: "flex items-baseline justify-between mb-6",
                    h2 { class: "font-mono text-12 tracking-wide uppercase text-ink-secondary", "已创建资源" }
                    p { class: "text-12 text-ink-faint", "当前为进程内配置，重启后会重置" }
                }
                if items.is_empty() {
                    div { class: "empty-state-panel zh",
                        "当前还没有欺骗资源。先创建一条配置，作为后续流量与分析能力的起点。"
                    }
                } else {
                    div { class: "grouped-object-list",
                        for (group_title, group_note, resources_in_group) in grouped_resources.into_iter() {
                            section { class: "object-group-section",
                                div { class: "object-group-head",
                                    h3 { class: "object-group-title zh", "{group_title}" }
                                    p { class: "object-group-note zh", "{group_note}" }
                                }
                                div { class: "space-y-4",
                                    for resource in resources_in_group.into_iter() {
                                        ManagedDdpResourceCard {
                                            resource: resource.clone(),
                                            on_remove: move |id: String| {
                                                let store = store;
                                                let mut feedback = feedback;
                                                let mut feedback_tone = feedback_tone;
                                                async move {
                                                    match intuitionlab_api::delete_ddp_resource(id.clone()).await {
                                                        Ok(_) => {
                                                            store.remove_resource(&id);
                                                            feedback_tone.set("success".to_string());
                                                            feedback.set(Some(format!("已删除欺骗资源 `{id}`。")));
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
