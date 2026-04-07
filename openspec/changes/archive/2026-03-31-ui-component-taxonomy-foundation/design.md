## Context

当前 UI 代码已经具备一批可复用组件，但它们的抽象层级并不一致：

- `FactChip`、`ServiceStatusChip` 更接近基础单元
- `FeedbackBanner` 更接近反馈组件
- `ConsoleShell`、`ServiceMarketingShell` 更接近页面壳
- `MetricCard`、`ActionTile`、`WorkspaceHero` 更接近页面模式组件

如果继续把这些组件放在同一层目录中，后续项目每增加一个新组件，都会先遇到“它到底算什么”这个问题。

## Goals / Non-Goals

**Goals:**

- 明确 UI 基础组件的共享名词边界
- 把 `components/` 从扁平目录重组为分层目录
- 保持现有外部导入面稳定，作为渐进式过渡

**Non-Goals:**

- 不在本轮引入新的视觉设计系统
- 不重写 feature 内业务组件
- 不一次性抽象所有未来可能出现的组件

## Decisions

### 1. 组件库分为四层

目录层级：

- `components/primitives`
- `components/feedback`
- `components/shells`
- `components/patterns`

这四层是当前项目最稳定的共享抽象。

### 2. 共享名词以“问题边界”定义

每个共享名词必须能回答：

- 它是什么
- 它解决什么问题
- 它不解决什么问题
- 它允许依赖谁

没有边界定义的名词，不进入基础组件体系。

### 3. 保持 `components/mod.rs` 作为稳定导出面

虽然内部目录分层，但对外仍保留：

- `crate::components::MetricCard`
- `crate::components::ConsoleShell`

这样可以先把结构理顺，不强迫全仓库同步改导入路径。

### 4. feature 组件继续留在 `features/*/components`

带明显领域语义的组件，例如：

- `AcgCreateForm`
- `ManagedDdpIncidentCard`

不进入基础组件库，而继续留在 feature 内。

## Risks / Trade-offs

- [目录层级增加] → 但换来更稳定的组件边界
- [有些组件层级仍可能调整] → 本轮先给出最小真实预览，不追求一次到位
- [导出面仍扁平] → 这是刻意保留的迁移缓冲层

## Migration Plan

1. 定义 `ui-component-taxonomy`
2. 重组 `components/` 内部目录
3. 保持统一导出面稳定
4. 运行 `cargo check` 与 smoke

## Open Questions

- 后续是否把 `patterns` 再细分为 `marketing` / `console` / `object-management`
