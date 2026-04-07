## Why

当前 research workspace 已经有完整文档和脚本，但团队在真正开始一场访谈前，仍需要手工拼接：该看哪份 prepared note、哪份角色访谈包、哪份 checklist、哪份现场简报。需要一个统一入口，直接输出当前样本位的最小执行包。

## What Changes

- 增加 `research:packet` 脚本
- 允许按 slot 输出当前访谈执行包；未指定时默认取下一个 prepared slot
- 在 README 中纳入该入口

## Capabilities

### New Capabilities
None.

### Modified Capabilities
- `research-workspace-ops`: 扩展研究工作台，使其支持按样本位输出最小访谈执行包

## Impact

- `scripts/research-packet.sh`
- root `package.json`
- `research/internet-exposure-governance/README.md`
