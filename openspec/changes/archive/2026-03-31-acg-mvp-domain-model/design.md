## Context

根据前一轮功能设计，ACG 在国内更像“应用接入治理平台”，而不是“开发者 API 门户”。因此 ACG 的 MVP 不能只围绕 `slug + upstream` 录入展开，而要至少覆盖：

- 入口对象
- 上游目标
- 路径/策略
- 环境与交付上下文
- 发布前校验

## Goals / Non-Goals

**Goals:**

- 定义足够支撑接入治理的最小领域对象
- 让第一阶段就具备基本冲突检测和交付语义
- 控制对象数量，避免在 MVP 期过度设计

**Non-Goals:**

- 不在本轮引入完整发布版本系统
- 不在本轮引入插件市场或复杂策略图
- 不在本轮实现真实网关执行逻辑

## Decisions

### 1. MVP 先保留一个聚合根，但拆出内部语义

MVP 阶段仍可以保留一个主对象聚合，避免对象数量爆炸，但其内部语义需要被显式表达，而不是继续只有平铺字段。

建议聚合根：

- `GatewayEntry`

建议其内部最小语义包含：

- `entry_slug`
- `display_name`
- `upstream_base_url`
- `path_mode`
- `environment`
- `entry_status`

### 2. 环境是 MVP 必要维度

国内真实使用中，同一入口往往至少区分：

- production
- staging
- testing

因此环境不应继续依赖用户自行在名称里编码，而应成为显式字段。

### 3. 路径策略不再只用 bool 表达

当前 `strip_prefix: bool` 对实现方便，但对产品语义太薄。MVP 应至少将其抽象为：

- `KeepPrefix`
- `StripPrefix`

后续如果需要扩展 rewrite，可再继续加枚举变体。

### 4. 状态是 MVP 必要能力

ACG 的对象不能永远只有“存在/不存在”，至少需要：

- `Draft`
- `Ready`
- `Disabled`

这样控制面才能表达“已定义但未交付”和“暂时停用”的差别。

### 5. MVP 先做基础冲突校验

第一阶段最值得实现的业务规则包括：

- 同一环境下 `entry_slug` 唯一
- `upstream_base_url` 必须合法
- 只有满足最小校验的对象才能进入 `Ready`

## Risks / Trade-offs

- [聚合根过大] → 先聚合、后拆分，优先保证 MVP 可实现
- [状态太少导致后续不足] → 先满足 Draft/Ready/Disabled，后续再引入 Release
- [路径策略抽象仍偏薄] → 对 MVP 足够，先避免继续停在布尔值语义

## Migration Plan

1. 固化本次领域模型设计
2. 在 `core` 中将 `AcgConfig` 升级为带状态与环境语义的对象
3. 再让 `api/ui` 反映这些新字段和规则

## Open Questions

- `environment` 是自由字符串还是固定枚举
- `Ready` 是否需要额外的校验结果对象支撑
