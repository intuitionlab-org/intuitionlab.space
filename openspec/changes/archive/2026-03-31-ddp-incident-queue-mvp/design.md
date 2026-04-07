## Context

当前 DDP 已有：

- 资源对象
- 事件对象
- 阶段、风险和状态

但还缺少“需要被运营和处置的工作项”这一层。没有这层，事件只能被看见，却很难进入真正的研判队列。

## Goals / Non-Goals

**Goals:**

- 定义最小可操作的 incident/case 队列对象
- 让其引用已存在事件
- 在 UI 中提供最小处置列表与状态

**Non-Goals:**

- 不做完整 SOAR
- 不做审批流或工单系统
- 不做复杂协作分派

## Decisions

### 1. MVP 先定义一个轻量处置对象

建议对象：

- `DdpIncident`

最小字段：

- `id`
- `event_id`
- `asset_entry_slug`
- `title`
- `status`
- `verdict`
- `summary`
- `created_at`

### 2. 处置状态先做最小三态

- `New`
- `Triaging`
- `Resolved`

### 3. 结论先做最小三态

- `Unknown`
- `Malicious`
- `Benign`

### 4. Incident 必须引用已存在事件

这保证系统不会出现漂浮的处置单。

## Risks / Trade-offs

- [和 event 状态重复] → 这是有意的，event 表达观测，incident 表达处置
- [对象层级继续增多] → 这是平台从“观察”走向“运营”的必要层
- [先不做 owner] → 保持 MVP 轻量，后续再扩协作字段

## Migration Plan

1. 固化工件
2. 在 `core` 中引入 incident 模型
3. 在 `api` 中暴露 incident CRUD
4. 在 `ui` 中增加处置页和摘要

## Open Questions

- 后续是否引入 `owner` 和 `case_source`
