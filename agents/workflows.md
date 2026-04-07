# Workflows

本文件注册本仓库支持的工作流。

## 工作流注册表

| 名称 | 入口命令 | 目标 | 自动推进 | 规则文件 |
| --- | --- | --- | --- | --- |
| `dev` | `研发：<主题>` | 标准研发工作流 | 是 | [workflow-dev.md](/root/loom/agents/workflow-dev.md) |
| `research` | `调研：<主题>` | 日常调研工作流 | 是 | [workflow-research.md](/root/loom/agents/workflow-research.md) |

## 选择规则

- 当用户使用 `研发：<主题>` 时，必须执行 `dev` 工作流。
- 当用户使用 `调研：<主题>` 时，必须执行 `research` 工作流。
- 如果用户没有明确指定工作流，不要直接猜测；先按通用门禁进入“探索”。
- 如果未来新增工作流，应先在本文件注册，再暴露对应命令。
