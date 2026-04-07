## Why

当前 research workspace 已经很完整，但真正开始执行访谈后，团队仍然需要快速回答几个管理问题：做了几访、还差几访、当前结论分数怎样、有没有新的反证。现在这些信息分散在 tracker、evidence log、scorecard 和 contradiction log 中，缺少一个轻量总览入口。

## What Changes

- 增加研究状态总览脚本
- 增加首轮 discovery 复盘议程模板
- 把当前 working direction 回填到 synthesis

## Capabilities

### New Capabilities
None.

### Modified Capabilities
- `research-workspace-ops`: 扩展研究工作台，使其支持研究进度总览和周期复盘

## Impact

- `scripts/research-status.sh`
- root `package.json`
- `research/internet-exposure-governance/*`
