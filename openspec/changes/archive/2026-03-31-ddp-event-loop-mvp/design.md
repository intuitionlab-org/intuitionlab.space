## Context

当前 DDP 已经有：

- 资源对象
- 部署区域
- 生命周期状态
- 标签与分组

但用户仍然无法在系统里表达：

- 某条资源被什么来源触发了
- 这次交互属于哪个攻击阶段
- 当前风险级别如何
- 事件是否还在处理中

这会让 DDP 继续停留在“资源管理台”，而不是“资源 + 观察 + 运营”的平台。

## Goals / Non-Goals

**Goals:**

- 定义一个最小但有业务意义的 DDP 事件对象
- 让事件与资源发生明确关联
- 让 UI 中至少有一页可以查看和创建事件记录
- 为后续 incident/case/attack-path 模型留下自然扩展位

**Non-Goals:**

- 不在本轮实现真实流量接入
- 不做自动化告警编排
- 不做完整 case 管理系统

## Decisions

### 1. MVP 事件对象聚焦“观察”而不是“告警系统”

MVP 事件对象建议最小字段：

- `event_id`
- `asset_entry_slug`
- `title`
- `source_ip`
- `attack_phase`
- `risk_level`
- `status`
- `summary`
- `observed_at`

这足够支撑：

- 资源触发记录
- 基础风险分类
- 处理状态跟踪

### 2. 事件状态先做最小三态

建议：

- `Open`
- `Investigating`
- `Closed`

### 3. 攻击阶段先做有限枚举

建议先覆盖国内护网/运营语境下最常见的几个阶段：

- `Reconnaissance`
- `CredentialAccess`
- `LateralMovement`
- `Execution`

### 4. 事件必须引用已存在资源

MVP 阶段最重要的业务规则之一是：事件不能漂在系统里，必须能追溯到某个 DDP 资源。

## Risks / Trade-offs

- [事件对象过薄] → 本轮目标是闭环最小成立，不追求一步到位
- [先用人工创建事件显得不真实] → 当前重点是把领域结构立起来，后续再接流量和探针
- [attack phase 枚举不够细] → 先用最稳定的阶段语义，后续再扩

## Migration Plan

1. 固化事件模型设计
2. 在 `core` 中引入事件对象和资源关联
3. 在 `api` 中暴露事件 CRUD
4. 在 `ui` 中增加事件页与总览摘要

## Open Questions

- 后续是否单独引入 `case_id`
- 是否需要把 `source_ip` 升级为更通用的 `source` 对象
