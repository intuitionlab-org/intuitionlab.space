use dioxus::prelude::{Signal, WritableExt};
use std::collections::BTreeMap;

pub fn group_acg_configs(
    items: &[intuitionlab_api::AcgConfigDto],
) -> Vec<(String, String, Vec<intuitionlab_api::AcgConfigDto>)> {
    let mut grouped = BTreeMap::<String, Vec<intuitionlab_api::AcgConfigDto>>::new();
    for item in items.iter().cloned() {
        grouped
            .entry(item.path_mode.clone())
            .or_default()
            .push(item);
    }

    ["strip_prefix", "keep_prefix"]
        .into_iter()
        .filter_map(|key| {
            grouped.remove(&key.to_string()).map(|items| {
                let title = if key == "strip_prefix" {
                    "剥离前缀"
                } else {
                    "保留前缀"
                }
                .to_string();
                let note = if key == "strip_prefix" {
                    "适合把 `/acg/{slug}` 前缀裁掉后再交给真实上游目标。"
                } else {
                    "适合需要在上游继续保留接入前缀语义的入口配置。"
                }
                .to_string();
                (title, note, items)
            })
        })
        .collect()
}

pub fn group_acg_upstreams(
    items: &[intuitionlab_api::AcgUpstreamTargetDto],
) -> Vec<(String, String, Vec<intuitionlab_api::AcgUpstreamTargetDto>)> {
    let mut grouped = BTreeMap::<String, Vec<intuitionlab_api::AcgUpstreamTargetDto>>::new();
    for item in items.iter().cloned() {
        grouped.entry(item.zone.clone()).or_default().push(item);
    }

    ["internal", "partner", "public_cloud"]
        .into_iter()
        .filter_map(|key| {
            grouped.remove(&key.to_string()).map(|items| {
                let title = match key {
                    "internal" => "内部目标",
                    "partner" => "合作目标",
                    "public_cloud" => "云上目标",
                    _ => "其他目标",
                }
                .to_string();
                let note = match key {
                    "internal" => "适合内部服务集群、私有运行面或站内受控目标。",
                    "partner" => "适合合作方接口、外部集成服务或受限开放目标。",
                    "public_cloud" => "适合部署在公有云边界上的业务节点或平台服务。",
                    _ => "这些目标被组织在同一组，便于后续继续细分。",
                }
                .to_string();
                (title, note, items)
            })
        })
        .collect()
}

pub fn reset_acg_config_form(
    name: &mut Signal<String>,
    slug: &mut Signal<String>,
    host: &mut Signal<String>,
    upstream_id: &mut Signal<String>,
    certificate_ref: &mut Signal<String>,
    environment: &mut Signal<String>,
    path_mode: &mut Signal<String>,
    status: &mut Signal<String>,
) {
    name.set(String::new());
    slug.set(String::new());
    host.set(String::new());
    upstream_id.set(String::new());
    certificate_ref.set(String::new());
    environment.set("production".to_string());
    path_mode.set("strip_prefix".to_string());
    status.set("draft".to_string());
}

pub fn reset_acg_upstream_form(
    name: &mut Signal<String>,
    slug: &mut Signal<String>,
    base_url: &mut Signal<String>,
    zone: &mut Signal<String>,
) {
    name.set(String::new());
    slug.set(String::new());
    base_url.set("https://service.internal".to_string());
    zone.set("internal".to_string());
}

pub fn upstream_host_label(url: &str) -> String {
    let trimmed = url
        .trim()
        .trim_start_matches("https://")
        .trim_start_matches("http://");
    trimmed.split('/').next().unwrap_or(trimmed).to_string()
}
