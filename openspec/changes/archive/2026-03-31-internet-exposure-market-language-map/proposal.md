## Why

当前 research workspace 已经具备较完整的执行系统，但还缺少一份系统化的“市场语言图谱”。不同公开来源对相近问题使用的词并不一致，例如 exposure management、external attack surface management、gateway control、deception、public entrypoint 等。如果不把这些语言先收敛，后续访谈和对外表达很容易在术语层面打架。

## What Changes

- 增加一份市场语言图谱
- 增加一份框架误读风险图谱
- 增加 `research:language-map` 入口

## Capabilities

### New Capabilities
None.

### Modified Capabilities
- `research-workspace-ops`: 扩展研究工作台，使其支持公开市场语境与内部工作概念的映射

## Impact

- `research/internet-exposure-governance/*`
- `scripts/research-language-map.sh`
- root `package.json`
