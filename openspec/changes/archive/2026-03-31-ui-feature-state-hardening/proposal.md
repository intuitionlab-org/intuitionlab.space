## Why

当前 ACG/DDP 的 system 页面都在各自页面内通过 `use_loader + use_signal` 持有列表副本，再手工执行 `push / retain / replace`。这会让同一服务域的多页共享状态缺少正式边界，后续一旦继续扩页，状态同步规则会越来越分散。

## What Changes

- 为 ACG 与 DDP 的 system 区域引入 feature 级共享状态层
- 使用嵌套路由 layout + Dioxus context provider 承载 feature store
- 让页面通过 store 动作更新共享列表，而不是各自直接改本地副本

## Capabilities

### New Capabilities

- `service-system-feature-state`: 定义 system 多页共享状态与页面动作边界

### Modified Capabilities

None.

## Impact

- `openspec/changes/ui-feature-state-hardening/*`
- `crates/ui`
