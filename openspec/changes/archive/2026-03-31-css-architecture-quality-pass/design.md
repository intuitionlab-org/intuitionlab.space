## Context

目前页面体验已经逐步成形，但 CSS 代码质量存在两个现实问题：

- 多处直接重复 `rounded-lg border border-line bg-[var(--surface-2)] p-6` 这类组合
- 一些 panel 类的边框、圆角、padding 和背景逻辑高度相似，却还在重复声明

这会让后续迭代越来越依赖记忆，而不是依赖一套可推导的样式系统。

## Goals / Non-Goals

**Goals:**

- 为 panel / empty state 建立更清晰的基础语义类
- 让页面中的 class 使用更短、更稳定、更易读
- 在不改变当前视觉方向的前提下提高 CSS 的维护性

**Non-Goals:**

- 不重做整套视觉设计
- 不引入外部 CSS 框架
- 不把当前手写样式体系改造成复杂 design token 平台

## Decisions

### 1. 引入基础 surface 语义类

新增如 `surface-panel`、`empty-state-panel` 这样的基础类，用来承载最常见的 panel 结构，而不是让页面一遍遍拼接边框、背景、圆角和 padding。

### 2. 在 CSS 内部抽公共 panel token

通过变量和 grouped selector 抽出 panel 共有的半径、padding 和边框语义。这样后面如果要统一调整 panel 密度，不需要逐块搜改。

### 3. 保持现有视觉，不做大规模 class 命名翻新

这轮更像质量收口，而不是彻底重写。因此只替换最重复、最影响维护的那部分，不做全仓类名大迁移。

## Risks / Trade-offs

- [重构后视觉细节偏移] → 优先只抽重复样式，不改颜色和布局节奏
- [新旧类并存一段时间] → 先处理高频部分，后续迭代中逐步替换剩余长类串
- [语义类过多] → 只保留基础 surface 级别，不把所有样式都抽成新类

## Migration Plan

1. 编写 change 工件
2. 在 `site.css` 中引入基础 surface 语义和 token
3. 替换高频重复长类串
4. 运行格式化、编译和 smoke

## Open Questions

- 暂无。本轮以最小可维护重构为准。
