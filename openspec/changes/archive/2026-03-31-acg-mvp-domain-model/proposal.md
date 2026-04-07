## Why

ACG 当前只有最小配置对象，无法承载“入口治理 + 上游装配 + 发布控制”这条真正的产品主线。要继续实现，必须先把 MVP 领域模型设计清楚，否则后面的 API 和页面都会围绕过薄的对象长歪。

## What Changes

- 为 ACG 定义 MVP 阶段的核心对象、状态和控制闭环
- 明确哪些能力属于第一阶段必须落地，哪些延后到发布控制和高级策略阶段
- 为后续 `core/api/ui/ffi` 实现提供统一的业务模型基础

## Capabilities

### New Capabilities

- `acg-mvp-domain-model`: 定义应用控制网关 MVP 阶段的领域对象、状态与最小业务规则

### Modified Capabilities

None.

## Impact

- `openspec/changes/acg-mvp-domain-model/*`
- 后续将直接影响 `crates/core`、`crates/api`、`crates/ui`
