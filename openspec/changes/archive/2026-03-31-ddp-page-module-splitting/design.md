## Context

当前 UI 层已经完成两轮结构切片：

- 平台控制台页的 support 模块
- ACG system 页的 support 模块

但 DDP 仍然保留三类大页面：

- `resources_page.rs`
- `events_page.rs`
- `incidents_page.rs`

这些页面都同时包含：

- 页面渲染
- grouping helper
- 表单 reset 逻辑
- 轻量数据预处理

## Goals / Non-Goals

**Goals:**

- 为 DDP system 页建立与 ACG 一致的 support 模块结构
- 让页面文件更聚焦于渲染与动作编排
- 保持现有行为和状态层不变

**Non-Goals:**

- 不重构 DDP feature store
- 不改组件 API
- 不调整任何交互文案或视觉设计

## Decisions

### 1. 新增 `features/ddp/system/support.rs`

support 模块承载：

- `group_ddp_resources`
- `group_ddp_events`
- `group_ddp_incidents`
- `parse_tags_input`
- 各页面表单 reset helper

### 2. 页面只保留“局部表单状态 + store 动作 + rsx”

页面主体中仍保留：

- `use_signal` 表单字段
- API 调用
- store 动作
- 反馈 banner

其余辅助逻辑移出页面主体。

## Risks / Trade-offs

- [support 模块可能过厚] → 本轮只收敛页面辅助逻辑，不放业务动作
- [收益看起来偏工程化] → 但这是让 DDP 结构质量追平 ACG 的必要动作
- [三页一起改动] → 但模式一致，适合一次统一切片

## Migration Plan

1. 定义 change artifacts
2. 创建 `ddp/system/support.rs`
3. 迁移三页辅助逻辑
4. 运行 `cargo check` 与 smoke

## Open Questions

- 后续是否继续把 DDP 页面的 copy/meta 计算也抽到更细的 support 子模块
