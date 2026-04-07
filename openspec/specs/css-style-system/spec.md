## Purpose

定义共享 surface 样式、empty state 语义和 CSS 结构可维护性的最低要求。

## Requirements

### Requirement: Repeated surface styles use shared CSS primitives
站点样式系统 SHALL 为高频重复的 panel 和 empty state 提供共享 CSS 基础语义，而不是在页面中持续拼接重复的长样式串。

#### Scenario: Surface panel is reused across service pages
- **WHEN** 页面需要渲染基础信息面板
- **THEN** 应优先复用共享 surface 类，而不是重复书写相同的边框、背景、圆角和 padding 组合

#### Scenario: Empty state uses shared primitive
- **WHEN** 页面渲染空状态面板
- **THEN** 应使用统一的 empty state 样式语义，保持跨页面一致性

### Requirement: CSS structure remains readable
`site.css` 及其后续演进 SHALL 以清晰的区块结构组织基础样式、surface 样式、组件样式和表单样式，保证后续迭代可维护。

#### Scenario: Panel-related rules are grouped coherently
- **WHEN** 开发者阅读或修改样式系统
- **THEN** 可以在统一的样式区块中找到 panel 和 empty state 的共享规则
