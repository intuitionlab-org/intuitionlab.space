## Context

当前 research workspace 已经具备完整执行能力，但输出给团队或利益相关方的“当前研究状态”还没有统一产物。

已存在：

- tracker
- evidence log
- contradiction log
- scorecard
- synthesis

缺失：

- 一键汇总这些信息的报告入口
- 一个适合给团队/老板同步的 update 模板

## Goals / Non-Goals

**Goals:**

- 提供一键研究报告入口
- 提供固定的 stakeholder update 模板
- 让研究状态更容易对外同步

**Non-Goals:**

- 不自动生成最终产品结论
- 不替代 synthesis
- 不构建完整 dashboard

## Decisions

### 1. 报告以 markdown 文本输出

原因：

- 与当前文件型 workspace 匹配
- 便于复制、粘贴和版本化

### 2. 模板和脚本同时存在

原因：

- 脚本适合快速状态汇总
- 模板适合结构化沟通
