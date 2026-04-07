## Why

ACG 现在虽然功能上可用，但在代码设计上有两处明显风险：一是配置读模型的组装逻辑被放在 `api` 层，二是部分状态流转实现还依赖跨 store 的临时读取。这会让 adapter 层承担本应属于 `core` 的职责，也会增加后续并发与演进时的复杂度。

## What Changes

- 在 `core` 中引入 ACG 配置视图查询模型
- 让 `api` 直接消费 `core` 的 ACG 读模型，而不是自行 join upstream 数据
- 重构 ACG 状态流转路径，避免在配置状态更新时依赖嵌套跨 store 读取

## Capabilities

### New Capabilities

- `acg-config-query-view`: 定义 ACG 配置的组装读模型与 adapter 复用要求

### Modified Capabilities

None.

## Impact

- `openspec/changes/acg-query-concurrency-hardening/*`
- `crates/core`
- `crates/api`
