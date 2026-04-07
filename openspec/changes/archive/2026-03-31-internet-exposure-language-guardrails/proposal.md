## Why

当前 research workspace 已经具备完整执行路径，但还缺少访谈语言层的统一护栏。没有稳定的中英术语表和提问措辞约束，团队在真实访谈中容易出现概念漂移和引导式提问，进而污染结论。

## What Changes

- 增加互联网暴露治理术语表
- 增加访谈措辞护栏
- 增加 `research:glossary` 入口

## Capabilities

### New Capabilities
None.

### Modified Capabilities
- `research-workspace-ops`: 扩展研究工作台，使其支持术语一致性与访谈语言护栏

## Impact

- `research/internet-exposure-governance/*`
- `scripts/research-glossary.sh`
- root `package.json`
