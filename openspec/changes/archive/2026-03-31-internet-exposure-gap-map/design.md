## Context

当前仓库中同时存在三类资产：

- 已实现的 ACG / DDP / web / desktop / query-state / hydration 能力
- 已建立的顶层产品定义
- 已建立的 research workspace

但它们之间还缺少一张“对照表”：

- 当前实现到底支撑了顶层治理模型的哪些部分
- 哪些部分仍明显缺失
- 哪些缺失属于“需要访谈验证”而不是“立即补实现”

## Goals / Non-Goals

**Goals:**

- 建立一版 current-state gap map
- 明确 next-phase opportunities
- 帮助后续研究区分定义问题与能力问题

**Non-Goals:**

- 不在本 change 中直接实现缺失能力
- 不在本 change 中重新设计现有架构
- 不把 gap map 伪装成市场事实

## Decisions

### 1. Gap map 以目标治理模型为纵轴

原因：

- 这样能直接回答“目标模型哪些部分已有支撑”

### 2. 机会清单只按“业务价值 + 结构缺口”组织

原因：

- 避免再次退回到按模块列零散 TODO

### 3. Gap map 属于 research 资产，不属于实现文档

原因：

- 它是为了指导 discovery 和产品路线，不是为了描述代码细节
