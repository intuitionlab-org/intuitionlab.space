## Context

根据前一轮功能设计，DDP 在国内更像“诱捕资源与观测运营平台”，而不是单纯的蜜罐列表。因此 DDP 的 MVP 不能只围绕 `protocol + entry_slug + response_profile` 录入展开，而要至少覆盖：

- 资源对象
- 暴露画像
- 运营分组
- 生命周期状态
- 交互事件入口

## Goals / Non-Goals

**Goals:**

- 定义足够支撑诱捕资源管理的最小领域对象
- 让第一阶段就具备资源状态和协议分层语义
- 为下一阶段事件模型留出清晰扩展位

**Non-Goals:**

- 不在本轮引入完整 incident/case 系统
- 不在本轮引入自动化响应编排
- 不在本轮实现复杂攻击路径分析

## Decisions

### 1. MVP 先保留一个主资源聚合

MVP 阶段仍以一个主资源聚合为中心，避免对象爆炸。

建议聚合根：

- `DeceptionAsset`

建议其内部最小语义包含：

- `asset_name`
- `protocol`
- `entry_slug`
- `response_profile`
- `deployment_zone`
- `asset_status`
- `tags`

### 2. 部署区域是 MVP 必要维度

国内真实场景里，资源很少只靠名称区分。至少要区分：

- internet edge
- intranet
- datacenter
- ot / industrial

因此部署区域应成为显式字段，而不是继续隐含在名称里。

### 3. 状态是 MVP 必要能力

资源对象至少需要：

- `Draft`
- `Active`
- `Retired`

这样才能表达“还在准备”“正在暴露”“已经下线”的区别。

### 4. MVP 先把事件入口预留出来

虽然本轮不做完整事件系统，但领域模型必须允许：

- 资源后续关联交互事件
- UI/API 能自然长出事件列表和分析页

### 5. MVP 先做基础唯一性和标签能力

第一阶段最值得实现的业务规则包括：

- 同一部署区域下 `entry_slug` 唯一
- `protocol` 必须在受支持列表中
- 资源可被标签和分组组织

## Risks / Trade-offs

- [先不引入事件对象显得偏薄] → 本轮先把资源骨架做实，避免过早拉复杂分析闭环
- [部署区域列表过早固定] → 可先以枚举 + 后续扩展方式设计
- [标签语义扩张过快] → 先作为简单分类能力，不引入复杂策略

## Migration Plan

1. 固化本次领域模型设计
2. 在 `core` 中将 `DdpResource` 升级为带状态、区域和标签语义的对象
3. 再让 `api/ui` 反映这些新字段和规则

## Open Questions

- `deployment_zone` 是固定枚举还是可扩展字典
- 事件模型是否在下一轮单独开 change 设计
