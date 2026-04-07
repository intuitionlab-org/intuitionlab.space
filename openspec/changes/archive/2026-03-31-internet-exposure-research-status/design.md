## Context

当前 research workspace 已解决“怎么做研究”的问题，但还没有很好解决“怎么管理研究进度”的问题。

团队如果想快速知道：

- 已准备和已完成多少访谈
- 已收集多少证据
- 是否已有明显反证
- 当前 scorecard 怎样

仍然要手工查看多个文档。

## Goals / Non-Goals

**Goals:**

- 提供一个轻量 research status 总览入口
- 提供固定的首轮复盘议程
- 让 synthesis 的 current direction 不再空白

**Non-Goals:**

- 不构建动态 dashboard
- 不自动判断研究结论
- 不替代人工复盘

## Decisions

### 1. 状态总览采用脚本输出，而不是新页面

原因：

- 轻量
- 快
- 与当前文件型 research workspace 匹配

### 2. 复盘议程单独成文

原因：

- 让团队每次用同样的结构过第一轮证据

### 3. synthesis 的 current direction 应明确写出当前工作假设

原因：

- 这能减少复盘时“我们现在到底在赌什么”再次被遗忘
