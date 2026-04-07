## Why

ACG 目前把上游目标直接写在配置对象里，导致“入口定义”和“上游装配”混成一个对象。这样虽然能跑，但控制面很难继续扩展，因为同一个上游一旦被多个入口复用，就缺少一个稳定、可管理的上游目标对象。

## What Changes

- 为 ACG 增加独立的 upstream target 对象
- 让 ACG 配置改为引用 upstream target，而不是直接保存裸 `upstream_base_url`
- 在控制台中增加 upstream target 管理页，并让配置页基于 upstream target 选择

## Capabilities

### New Capabilities

- `acg-upstream-targeting`: 定义 ACG 上游目标对象、引用关系与最小管理流程

### Modified Capabilities

None.

## Impact

- `openspec/changes/acg-upstream-target-mvp/*`
- `crates/core`
- `crates/api`
- `crates/ui`
