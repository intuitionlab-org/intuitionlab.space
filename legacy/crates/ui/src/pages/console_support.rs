use crate::route::Route;

pub struct SpotlightCopy {
    pub title: String,
    pub summary: String,
    pub points: Vec<String>,
}

pub struct QuickAction {
    pub eyebrow: String,
    pub title: String,
    pub desc: String,
    pub meta: String,
    pub to: Route,
}

pub struct RecentActivity {
    pub eyebrow: String,
    pub title: String,
    pub detail: String,
    pub meta: String,
    pub to: Route,
    pub created_at: u64,
}

pub fn spotlight_copy(
    acg_upstreams: &[intuitionlab_api::AcgUpstreamTargetDto],
    acg_configs: &[intuitionlab_api::AcgConfigDto],
    ddp_resources: &[intuitionlab_api::DdpResourceDto],
) -> SpotlightCopy {
    match (acg_upstreams.last(), acg_configs.last(), ddp_resources.last()) {
        (None, None, None) => SpotlightCopy {
            title: "先建立第一批平台对象".to_string(),
            summary: "控制台已经可用，但当前还没有任何 ACG 上游、配置或 DDP 资源。先把第一批对象登记出来，平台工作流才真正开始。".to_string(),
            points: vec![
                "优先动作：进入 ACG 上游页，建立第一条 upstream target。".to_string(),
                "第二步：进入 ACG 配置页，让入口对象开始引用上游目标。".to_string(),
                "第三步：进入 DDP 资源页，建立第一批诱捕资源骨架。".to_string(),
                "完成后，平台首页会开始展示最近活动和跨服务摘要。".to_string(),
            ],
        },
        (Some(upstream), None, None) => SpotlightCopy {
            title: "ACG 上游已起步，下一步建立入口配置".to_string(),
            summary: "平台已经具备第一个 ACG upstream target，但入口配置还没有出现。现在最有价值的是把入口对象和目标对象连接起来。".to_string(),
            points: vec![
                format!("最近 ACG 上游：`{}`。", upstream.slug),
                "建议接下来进入 ACG 配置页，建立第一条引用该上游的入口配置。".to_string(),
                "等入口与上游关系稳定后，再继续扩 DDP 资源链路。".to_string(),
            ],
        },
        (Some(_), Some(acg), None) => SpotlightCopy {
            title: "ACG 已形成两层对象，下一步补齐 DDP".to_string(),
            summary: "平台已经具备 ACG 的上游对象和入口配置，但欺骗防御平台还没有资源对象。现在最有价值的是让第二条服务链路也开始产生真实数据。".to_string(),
            points: vec![
                format!("最近 ACG 标识：`{}`。", acg.slug),
                "建议接下来登记一条 DDP 资源，形成跨服务操作节奏。".to_string(),
                "等两侧都有对象后，再继续扩展各自的多页 system。".to_string(),
            ],
        },
        (None, Some(acg), None) => SpotlightCopy {
            title: "ACG 配置已起步，但对象边界还需要补齐".to_string(),
            summary: "当前已经有 ACG 配置，但还没有独立的 upstream target。现在最值得推进的是把目标对象从入口配置中拆出来。".to_string(),
            points: vec![
                format!("最近 ACG 标识：`{}`。", acg.slug),
                "建议进入 ACG 上游页，补齐第一批 upstream target。".to_string(),
                "完成后，配置页会形成更清晰的引用关系。".to_string(),
            ],
        },
        (None, None, Some(resource)) => SpotlightCopy {
            title: "DDP 已起步，下一步补齐 ACG".to_string(),
            summary: "欺骗防御平台已经开始组织资源，但应用控制网关还没有对象。现在最值得推进的是把接入控制面也建立起来。".to_string(),
            points: vec![
                format!("最近 DDP 资源标识：`{}`。", resource.entry_slug),
                "建议接下来先创建 ACG 上游对象，再建立第一条入口配置。".to_string(),
                "完成后，平台首页会形成更完整的跨服务摘要。".to_string(),
            ],
        },
        (Some(upstream), None, Some(resource)) => SpotlightCopy {
            title: "ACG 上游与 DDP 都已起步，下一步补上入口配置".to_string(),
            summary: "当前已经有 ACG 上游对象和 DDP 资源，但入口配置还没有出现。现在最有价值的是让 ACG 入口层完成最小闭环。".to_string(),
            points: vec![
                format!("最近 ACG 上游：`{}`。", upstream.slug),
                format!("最近 DDP 标识：`{}`。", resource.entry_slug),
                "建议进入 ACG 配置页，建立第一条引用现有上游的入口配置。".to_string(),
            ],
        },
        (_, Some(acg), Some(resource)) => SpotlightCopy {
            title: "平台骨架已经成形，可以继续提高操作密度".to_string(),
            summary: format!(
                "当前平台已登记 {} 个 ACG 上游、{} 条 ACG 配置与 {} 条 DDP 资源。下一步不再只是“能不能用”，而是继续提高每个服务 system 的操作密度与清晰度。",
                acg_upstreams.len(),
                acg_configs.len(),
                ddp_resources.len()
            ),
            points: vec![
                format!("最近 ACG 标识：`{}`。", acg.slug),
                format!("最近 DDP 标识：`{}`。", resource.entry_slug),
                "建议优先进入具体服务页，继续整理资源分层和页面节奏。".to_string(),
            ],
        },
    }
}

pub fn console_actions(
    acg_upstream_count: usize,
    acg_config_count: usize,
    ddp_count: usize,
) -> Vec<QuickAction> {
    vec![
        QuickAction {
            eyebrow: "ACG".to_string(),
            title: "维护应用控制网关对象".to_string(),
            desc: "先整理 upstream target，再维护入口配置与路径策略。".to_string(),
            meta: if acg_upstream_count == 0 {
                "当前还没有上游对象，适合先建立第一批 upstream target。".to_string()
            } else {
                format!(
                    "当前已有 {} 个上游对象、{} 条配置。",
                    acg_upstream_count, acg_config_count
                )
            },
            to: Route::ConsoleAcgUpstreams {},
        },
        QuickAction {
            eyebrow: "ACG".to_string(),
            title: "继续维护入口配置".to_string(),
            desc: "进入配置页，继续组织入口主机、证书和路径策略。".to_string(),
            meta: if acg_config_count == 0 {
                "当前还没有配置，适合让第一条入口对象开始引用上游目标。".to_string()
            } else {
                format!("当前已有 {} 条配置，可继续补充或清理。", acg_config_count)
            },
            to: Route::ConsoleAcgConfigs {},
        },
        QuickAction {
            eyebrow: "DDP".to_string(),
            title: "登记欺骗防御资源".to_string(),
            desc: "进入资源页，继续定义协议、接入标识与响应画像。".to_string(),
            meta: if ddp_count == 0 {
                "当前还没有资源，适合建立第一批诱捕对象。".to_string()
            } else {
                format!("当前已有 {} 条资源，可继续扩展资源池。", ddp_count)
            },
            to: Route::ConsoleDdpResources {},
        },
        QuickAction {
            eyebrow: "Platform".to_string(),
            title: "回到服务目录重看整体结构".to_string(),
            desc: "当你需要重新审视服务边界、命名和平台定位时，回到服务层重新校准。".to_string(),
            meta: "适合在扩展新服务或调整叙事时使用。".to_string(),
            to: Route::Services {},
        },
    ]
}

pub fn recent_activity(
    acg_upstreams: &[intuitionlab_api::AcgUpstreamTargetDto],
    acg_configs: &[intuitionlab_api::AcgConfigDto],
    ddp_resources: &[intuitionlab_api::DdpResourceDto],
) -> Vec<RecentActivity> {
    let mut items = acg_upstreams
        .iter()
        .map(|upstream| RecentActivity {
            eyebrow: "ACG · 应用控制网关".to_string(),
            title: format!("登记了上游目标 `{}`", upstream.name),
            detail: format!("目标标识：{} · 地址：{}", upstream.slug, upstream.base_url),
            meta: String::new(),
            to: Route::ConsoleAcgUpstreams {},
            created_at: upstream.created_at.parse::<u64>().unwrap_or(0),
        })
        .chain(acg_configs.iter().map(|config| RecentActivity {
            eyebrow: "ACG · 应用控制网关".to_string(),
            title: format!("登记了配置 `{}`", config.name),
            detail: format!(
                "接入标识：{} · 上游目标：{}",
                config.slug, config.upstream_name
            ),
            meta: String::new(),
            to: Route::ConsoleAcgConfigs {},
            created_at: config.created_at.parse::<u64>().unwrap_or(0),
        }))
        .chain(ddp_resources.iter().map(|resource| RecentActivity {
            eyebrow: "DDP · 欺骗防御平台".to_string(),
            title: format!("登记了资源 `{}`", resource.name),
            detail: format!(
                "协议：{} · 接入标识：{}",
                resource.protocol, resource.entry_slug
            ),
            meta: String::new(),
            to: Route::ConsoleDdpResources {},
            created_at: resource.created_at.parse::<u64>().unwrap_or(0),
        }))
        .collect::<Vec<_>>();

    items.sort_by(|a, b| b.created_at.cmp(&a.created_at));

    items
        .into_iter()
        .take(6)
        .enumerate()
        .map(|(index, mut item)| {
            item.meta = match index {
                0 => "最新变更".to_string(),
                1 | 2 => "最近变更".to_string(),
                _ => "较早变更".to_string(),
            };
            item
        })
        .collect()
}

pub fn console_service_meta(
    service_id: &str,
    acg_upstreams: &[intuitionlab_api::AcgUpstreamTargetDto],
    acg_configs: &[intuitionlab_api::AcgConfigDto],
    ddp_resources: &[intuitionlab_api::DdpResourceDto],
) -> (String, String, String) {
    match service_id {
        "acg" => (
            "入口配置".to_string(),
            acg_configs.len().to_string(),
            if acg_configs.is_empty() {
                acg_upstreams
                    .last()
                    .map(|u| format!("上游对象：{}", u.slug))
                    .unwrap_or_else(|| "暂无上游与配置".to_string())
            } else {
                format!(
                    "上游对象：{} · 最新标识：{}",
                    acg_upstreams.len(),
                    acg_configs
                        .last()
                        .map(|g| g.slug.clone())
                        .unwrap_or_else(|| "-".to_string())
                )
            },
        ),
        "ddp" => (
            "资源总数".to_string(),
            ddp_resources.len().to_string(),
            ddp_resources
                .last()
                .map(|r| format!("最新标识：{}", r.entry_slug))
                .unwrap_or_else(|| "暂无资源".to_string()),
        ),
        _ => (
            "状态".to_string(),
            "-".to_string(),
            "未注册的服务标识".to_string(),
        ),
    }
}
