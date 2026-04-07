## Why

ACG 现在虽然已经有 `Draft / Ready / Disabled` 状态，但它们仍然更像静态字段，而不是可操作的交付语义。没有显式状态流转，控制面还不能真正表达“可以交付”“暂时下线”这些最基本的发布动作。

## What Changes

- 为 ACG 引入最小状态流转能力
- 明确哪些状态转换是允许的，哪些需要通过校验
- 在控制台中提供最小的发布/停用动作入口

## Capabilities

### New Capabilities

- `acg-release-flow`: 定义 ACG 在 MVP 阶段的最小发布语义与状态流转规则

### Modified Capabilities

None.

## Impact

- `openspec/changes/acg-release-flow-mvp/*`
- `crates/core`
- `crates/api`
- `crates/ui`
