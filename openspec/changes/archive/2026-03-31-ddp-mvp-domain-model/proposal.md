## Why

DDP 当前只有最小资源对象，无法支撑“诱捕资源管理 + 交互事件分析”这条真正的产品主线。要继续实现，必须先把 MVP 领域模型设计清楚，否则后面的 API 和页面都会围绕过薄的资源记录继续堆砌。

## What Changes

- 为 DDP 定义 MVP 阶段的核心对象、状态和观测闭环
- 明确哪些能力属于第一阶段必须落地，哪些延后到更重的分析运营阶段
- 为后续 `core/api/ui/ffi` 实现提供统一的业务模型基础

## Capabilities

### New Capabilities

- `ddp-mvp-domain-model`: 定义欺骗防御平台 MVP 阶段的领域对象、状态与最小业务规则

### Modified Capabilities

None.

## Impact

- `openspec/changes/ddp-mvp-domain-model/*`
- 后续将直接影响 `crates/core`、`crates/api`、`crates/ui`
