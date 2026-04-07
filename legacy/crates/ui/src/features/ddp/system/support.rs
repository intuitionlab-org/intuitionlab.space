use dioxus::prelude::{Signal, WritableExt};
use std::collections::BTreeMap;

pub fn group_ddp_resources(
    items: &[intuitionlab_api::DdpResourceDto],
) -> Vec<(String, String, Vec<intuitionlab_api::DdpResourceDto>)> {
    let mut grouped = BTreeMap::<String, Vec<intuitionlab_api::DdpResourceDto>>::new();
    for item in items.iter().cloned() {
        grouped.entry(item.protocol.clone()).or_default().push(item);
    }

    grouped
        .into_iter()
        .map(|(protocol, items)| {
            let title = protocol.to_ascii_uppercase();
            let note = match protocol.as_str() {
                "http" => "适合承载 Web 门户、登录页和管理入口等可交互表面。",
                "ssh" => "适合承载运维入口、凭证试探和命令行交互类资源。",
                "smb" => "适合承载共享目录、文件诱饵和内网文档表面。",
                _ => "当前协议资源被组织在这一组，便于后续继续扩展和观察。",
            }
            .to_string();
            (title, note, items)
        })
        .collect()
}

pub fn group_ddp_events(
    items: &[intuitionlab_api::DdpEventDto],
) -> Vec<(String, String, Vec<intuitionlab_api::DdpEventDto>)> {
    let mut grouped = BTreeMap::<String, Vec<intuitionlab_api::DdpEventDto>>::new();
    for item in items.iter().cloned() {
        grouped.entry(item.status.clone()).or_default().push(item);
    }

    ["open", "investigating", "closed"]
        .into_iter()
        .filter_map(|status| {
            grouped.remove(&status.to_string()).map(|items| {
                let (title, note) = match status {
                    "open" => ("Open 事件", "刚被记录、尚未进入明确处理过程。"),
                    "investigating" => ("Investigating 事件", "已进入研判或持续观察阶段。"),
                    "closed" => ("Closed 事件", "已完成处理或归档。"),
                    _ => ("其他事件", "当前事件被组织在这一组。"),
                };
                (title.to_string(), note.to_string(), items)
            })
        })
        .collect()
}

pub fn group_ddp_incidents(
    items: &[intuitionlab_api::DdpIncidentDto],
) -> Vec<(String, String, Vec<intuitionlab_api::DdpIncidentDto>)> {
    let mut grouped = BTreeMap::<String, Vec<intuitionlab_api::DdpIncidentDto>>::new();
    for item in items.iter().cloned() {
        grouped.entry(item.status.clone()).or_default().push(item);
    }

    ["new", "triaging", "resolved"]
        .into_iter()
        .filter_map(|status| {
            grouped.remove(&status.to_string()).map(|items| {
                let (title, note) = match status {
                    "new" => ("New 队列", "刚进入视野，尚未展开具体研判。"),
                    "triaging" => ("Triaging 队列", "已经进入分析和跟进过程。"),
                    "resolved" => ("Resolved 队列", "已经形成结论并结束本轮处理。"),
                    _ => ("其他队列", "当前队列项被组织在这一组。"),
                };
                (title.to_string(), note.to_string(), items)
            })
        })
        .collect()
}

pub fn parse_tags_input(value: &str) -> Vec<String> {
    value
        .split(',')
        .map(|item| item.trim().to_string())
        .filter(|item| !item.is_empty())
        .collect()
}

pub fn reset_ddp_resource_form(
    name: &mut Signal<String>,
    entry_slug: &mut Signal<String>,
    response_profile: &mut Signal<String>,
    deployment_zone: &mut Signal<String>,
    status: &mut Signal<String>,
    tags: &mut Signal<String>,
) {
    name.set(String::new());
    entry_slug.set(String::new());
    response_profile.set("credential-harvest".to_string());
    deployment_zone.set("internet_edge".to_string());
    status.set("draft".to_string());
    tags.set(String::new());
}

pub fn reset_ddp_event_form(
    asset_entry_slug: &mut Signal<String>,
    title: &mut Signal<String>,
    source_ip: &mut Signal<String>,
    attack_phase: &mut Signal<String>,
    risk_level: &mut Signal<String>,
    status: &mut Signal<String>,
    summary: &mut Signal<String>,
) {
    asset_entry_slug.set(String::new());
    title.set(String::new());
    source_ip.set("10.10.4.21".to_string());
    attack_phase.set("reconnaissance".to_string());
    risk_level.set("medium".to_string());
    status.set("open".to_string());
    summary.set(String::new());
}

pub fn reset_ddp_incident_form(
    event_id: &mut Signal<String>,
    title: &mut Signal<String>,
    status: &mut Signal<String>,
    verdict: &mut Signal<String>,
    summary: &mut Signal<String>,
) {
    event_id.set(String::new());
    title.set(String::new());
    status.set("new".to_string());
    verdict.set("unknown".to_string());
    summary.set(String::new());
}
