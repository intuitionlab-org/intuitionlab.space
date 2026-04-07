## Context

当前 tracker 已经定义了明确状态：

- prepared
- scheduled
- completed
- blocked

但实际状态变更仍然需要人手改 markdown 表格。

## Goals / Non-Goals

**Goals:**

- 降低 tracker 维护摩擦
- 减少 markdown 表格手改错误
- 为后续真实访谈执行提供更顺手的操作流

**Non-Goals:**

- 不自动更新 evidence / scorecard / synthesis
- 不自动判断 interview 质量
- 不引入复杂数据库或任务系统

## Decisions

### 1. 脚本只修改一个 slot

原因：

- 风险小
- 易于理解
- 易于验证

### 2. 支持 `TRACKER_PATH` 覆盖

原因：

- 方便在测试时对临时文件做验证
- 不需要污染真实 tracker
