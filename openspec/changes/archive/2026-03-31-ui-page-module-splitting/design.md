## Context

前几轮已经完成：

- adapter 层切片
- core service 切片
- feature 级共享状态

但 UI 页面层仍有两个明显的大文件来源：

- 平台控制台页中混杂了 copy/data shaping 与 JSX
- ACG system 页中混杂了 reset/grouping 等辅助函数与页面主体

这会让 UI 层继续停留在“页面越做越厚”的状态。

## Goals / Non-Goals

**Goals:**

- 把页面支撑逻辑从 JSX 主文件中拆出来
- 保持页面入口、路由和行为稳定
- 为后续继续切片其他大页面建立模式

**Non-Goals:**

- 不改变页面视觉或交互流程
- 不在本轮继续切 DDP 页面辅助函数
- 不引入新的状态层

## Decisions

### 1. 平台控制台页使用 `console_support` 模块

将以下内容抽离：

- 结构化 copy
- quick action 计算
- recent activity 计算
- service pulse/meta 计算

页面文件保留：

- loader
- 轻量数据装配
- rsx 渲染

### 2. ACG system 页使用 `support` 模块

将以下内容抽离：

- grouping helper
- form reset helper
- URL/host label helper

这样 `configs_page.rs` 与 `upstreams_page.rs` 可以更聚焦于页面本身。

## Risks / Trade-offs

- [文件数增多] → 但换来每个文件职责更稳定
- [support 模块可能重新膨胀] → 本轮只容纳页面辅助逻辑，不承载业务动作
- [收益看起来不如功能新增直观] → 但这是后续 UI 演进的必要维护动作

## Migration Plan

1. 定义 change artifacts
2. 抽离平台控制台支撑模块
3. 抽离 ACG system support 模块
4. 运行 `cargo check` 与 smoke

## Open Questions

- 后续是否对 DDP 的 resources/events/incidents 页面做同样的切片
