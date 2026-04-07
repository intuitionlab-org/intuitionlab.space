## Context

ACG 在前几轮已经具备：

- 入口主机建模
- 证书引用
- Ready / Disabled 发布语义
- 配置原位编辑

但“上游目标”仍然只是配置对象中的一个裸地址字符串。这会直接带来几个问题：

- 同一个上游无法被稳定复用
- 上游对象没有独立命名与管理面
- 入口对象继续承载过多语义

前面的功能设计已经明确把 `UpstreamTarget` 作为 ACG 的核心对象之一，因此现在应把它从 `AcgConfig` 中独立出来。

## Goals / Non-Goals

**Goals:**

- 引入独立的 ACG upstream target 对象
- 让 ACG 配置引用 upstream target，而不是直接保存裸地址
- 在控制台中提供独立 upstream 管理页，并让配置页基于引用工作

**Non-Goals:**

- 不实现完整 upstream pool / 负载均衡组
- 不引入健康检查、权重或灰度分流
- 不在本轮实现 route policy / auth policy 等更重对象

## Decisions

### 1. MVP 先引入单目标 `AcgUpstreamTarget`

上游对象先保持轻量，但必须独立命名和可被引用。

建议最小字段：

- `id`
- `name`
- `slug`
- `base_url`
- `zone`
- `created_at`

其中 `zone` 用于表达上游的大致归属上下文，例如：

- `internal`
- `partner`
- `public_cloud`

### 2. ACG 配置只保存 `upstream_id`

`AcgConfig` 在领域层不再直接保存 `upstream_base_url`，而是保存：

- `upstream_id`

这样可以明确对象边界：配置负责入口与交付语义，上游对象负责目标装配。

为了保持 UI 简洁，HTTP DTO 可以返回富化后的：

- `upstream_id`
- `upstream_name`
- `upstream_base_url`

### 3. 删除 upstream target 时必须检查引用关系

如果某个 upstream target 已被配置引用，删除必须失败。

这是最基本的引用完整性保护，避免控制面出现悬空配置。

### 4. 控制台为 upstream target 提供独立页

ACG shell 增加一个新 tab：

- `总览`
- `上游`
- `配置`

上游页沿用已经成熟的“同页 create/edit 双模式”，避免重新发明交互。

### 5. 配置页改为选择 upstream target

配置页不再直接录入上游地址，而是选择一个已有 upstream target。

如果当前还没有任何 upstream target，页面应明确提示用户先创建上游对象。

## Risks / Trade-offs

- [对象数增多] → 会增加第一步录入成本，但换来长期可维护性
- [DTO 需要富化 join] → API 会多做一次对象拼装，但 UI 会更简单
- [暂不做 upstream pool] → 复用关系解决了，但高阶流量能力还要后续继续补

## Migration Plan

1. 定义 `acg-upstream-targeting` change artifacts
2. 在 `core` 中引入 upstream target 对象和配置引用关系
3. 在 `api` 中暴露 upstream CRUD 与富化后的配置合约
4. 在 `ui` 中增加 upstream 页并改造配置页
5. 运行 `cargo check` 与 smoke 验证主链路

## Open Questions

- 后续 upstream target 是否升级为 target group / pool
