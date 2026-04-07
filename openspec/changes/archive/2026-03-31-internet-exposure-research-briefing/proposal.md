## Why

当前 research workspace 已经具备首轮 discovery 所需的大部分模板与记录结构，但还缺少团队对齐和执行质量保障的两类资产：一份能在访谈前快速统一口径的 briefing，以及一套能在访谈后快速检查记录质量和推动收敛的 runbook。没有这两层，首轮研究仍然容易在执行细节上依赖个人经验。

## What Changes

- 增加互联网暴露治理的当前立场 briefing
- 增加首轮访谈后的分析 runbook
- 增加访谈记录质量检查脚本与 npm 入口

## Capabilities

### New Capabilities
None.

### Modified Capabilities
- `research-workspace-ops`: 扩展研究工作台，使其支持研究前 briefing 和研究后质量检查

## Impact

- `research/internet-exposure-governance/*`
- `scripts/check-interview-note.sh`
- root `package.json`
