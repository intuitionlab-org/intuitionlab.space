## Why

DDP 现在已经有资源对象，但还没有“资源被触发后如何形成观察和运营闭环”的最小模型。没有事件层，资源平台依然更像资源录入器，而不是能支撑研判和运营的防御平台。

## What Changes

- 为 DDP 定义 MVP 阶段的交互事件对象
- 建立资源与事件之间的最小关联链路
- 在控制台中提供事件页与总览摘要，让 DDP 形成“资源 -> 事件”的第一层闭环

## Capabilities

### New Capabilities

- `ddp-event-loop`: 定义 DDP MVP 阶段的交互事件对象、状态与基础运营闭环

### Modified Capabilities

None.

## Impact

- `openspec/changes/ddp-event-loop-mvp/*`
- `crates/core`
- `crates/api`
- `crates/ui`
