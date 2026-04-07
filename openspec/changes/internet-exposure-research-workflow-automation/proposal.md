## Why

当前 research workspace 已经有完整的执行包和状态查看入口，但实际访谈一旦开始，团队仍要手工编辑 tracker 表格，把样本位从 `prepared` 改成 `scheduled` 或 `completed`。这既浪费时间，也容易改错 markdown 表格。

## What Changes

- 增加 `research:schedule`，将指定样本位标记为 `scheduled` 并写入候选人
- 增加 `research:complete`，将指定样本位标记为 `completed` 并写入候选人和 main takeaway
- 允许脚本通过 `TRACKER_PATH` 覆盖目标文件，便于安全验证

## Capabilities

### New Capabilities
None.

### Modified Capabilities
- `research-workspace-ops`: 扩展研究工作台，使其支持样本位状态自动流转

## Impact

- `scripts/research-schedule.sh`
- `scripts/research-complete.sh`
- root `package.json`
- `research/internet-exposure-governance/README.md`
