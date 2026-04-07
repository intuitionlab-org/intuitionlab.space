## Context

当前 research workspace 已经具备：

- 假设与样本计划
- 中英访谈包
- 证据日志与记分卡
- public case briefs

但还有两个会影响实际执行质量的问题：

1. 开始访谈前，团队缺少一份简洁 briefing 来统一当前立场
2. 访谈结束后，虽然有模板和 checklist，但缺少自动化的最小质量检查

## Goals / Non-Goals

**Goals:**

- 让团队能在访谈开始前快速统一口径
- 让访谈记录质量检查更一致
- 让 runbook 与脚本真正服务第一轮 discovery

**Non-Goals:**

- 不构建复杂研究系统
- 不替代真实分析判断
- 不扩展新的研究主题

## Decisions

### 1. 增加 briefing 文档

原因：

- 首轮访谈前最需要的是“我们现在到底怎么定义问题”
- 这份 briefing 应短于完整 synthesis，更适合带进访谈准备会

### 2. 增加质量检查脚本

原因：

- 模板和 checklist 已存在，但仍需要最小自动化来防止漏项
- 目标不是评分，而是快速发现结构缺失

### 3. Runbook 独立于 checklist

原因：

- checklist 更适合访谈后即时执行
- runbook 更适合批量回顾和研究节奏管理
