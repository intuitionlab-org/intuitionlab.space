## Context

当前 workspace 已经有：

- `research:status`
- `research:next`
- tracker
- scorecard
- contradiction rules

但还没有把这些东西真正串成“该优先验证哪条结论”的建议。
同时，随着 mock 示例增多，evidence log 污染风险也在上升。

## Goals / Non-Goals

**Goals:**

- 给出当前最弱结论的聚焦建议
- 给出与这些结论最匹配的 prepared 访谈位
- 检查 evidence log 是否误用了 mock 资产

**Non-Goals:**

- 不自动修改 tracker 或 scorecard
- 不自动判断哪条结论已经成立
- 不代替人工研究决策

## Decisions

### 1. `research:focus` 基于 scorecard 的最低分

原因：

- score 最低的结论通常最值得下一轮优先补证

### 2. 槽位推荐用简单规则映射

原因：

- 当前样本位数量很小，没必要引入复杂匹配系统

### 3. evidence log 只做污染检查，不做质量评分

原因：

- 当前主要风险是 mock 污染，不是格式复杂度
