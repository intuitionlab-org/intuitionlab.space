## Why

当前 research workspace 已经能驱动 discovery 执行，但还缺少一个统一的研究产出入口。没有可快速生成的状态报告和对外同步模板，后续每次需要向团队或利益相关方汇报时，仍要手工拼接 tracker、scorecard、evidence 和 synthesis。

## What Changes

- 增加研究状态报告生成脚本
- 增加 stakeholder update 模板
- 将研究报告入口纳入 root `package.json` 与 research README

## Capabilities

### New Capabilities
None.

### Modified Capabilities
- `research-workspace-ops`: 扩展研究工作台，使其支持状态汇总和对外同步

## Impact

- `scripts/research-report.sh`
- `research/internet-exposure-governance/*`
- root `package.json`
