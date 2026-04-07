## Why

当前 research workspace 已经具备大量准备资产，但还有一个关键执行风险：团队可能把 mock 样本、prepared 记录和真实访谈记录混在一起使用，导致 evidence、scorecard 和 synthesis 被污染。还缺少一个“下一访建议”入口，帮助团队直接知道下一步该填哪一份记录。

## What Changes

- 增加真实证据规则文档
- 增加 `research:next` 脚本，给出下一访建议
- 明确 tracker 的状态约定

## Capabilities

### New Capabilities
None.

### Modified Capabilities
- `research-workspace-ops`: 扩展研究工作台，使其对真实证据和示范样本有更清晰的边界，并支持下一访建议

## Impact

- `research/internet-exposure-governance/*`
- `scripts/research-next.sh`
- root `package.json`
