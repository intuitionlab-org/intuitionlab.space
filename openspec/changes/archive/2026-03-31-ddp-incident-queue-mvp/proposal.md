## Why

DDP 已经具备资源和事件，但事件仍然只是观测记录。对于国内安全运营场景来说，还缺少“哪些事件需要进入处置队列、谁在处理、目前结论是什么”这一层最小运营闭环。

## What Changes

- 为 DDP 增加最小 incident/case 队列模型
- 建立事件到处置队列的关联
- 在控制台中提供处置页，让 DDP 从“资源 + 事件”进入“资源 + 事件 + 处置队列”

## Capabilities

### New Capabilities

- `ddp-incident-queue`: 定义 DDP MVP 阶段的最小处置对象、状态与事件关联规则

### Modified Capabilities

None.

## Impact

- `openspec/changes/ddp-incident-queue-mvp/*`
- `crates/core`
- `crates/api`
- `crates/ui`
