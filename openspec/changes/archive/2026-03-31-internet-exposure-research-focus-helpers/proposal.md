## Why

当前 research workspace 已经能给出状态和下一访列表，但还缺少一个更高价值的助手：把“当前最弱结论”与“下一步最应该访的角色/样本位”直接连起来。同时还缺一个简单护栏，防止 mock 样本误混进正式 evidence log。

## What Changes

- 增加 `research:focus` 脚本
- 增加 `research:check:evidence` 脚本
- 将这两个入口纳入 root `package.json` 与 README

## Capabilities

### New Capabilities
None.

### Modified Capabilities
- `research-workspace-ops`: 扩展研究工作台，使其能根据当前最弱结论指导下一步访谈焦点，并检查 evidence log 污染风险

## Impact

- `scripts/research-focus.sh`
- `scripts/check-evidence-log.sh`
- root `package.json`
- `research/internet-exposure-governance/README.md`
