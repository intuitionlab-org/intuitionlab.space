## Why

ACG 控制台已经可以创建、查看和发布对象，但还不能修改已有配置。对于真实接入治理场景来说，这会让控制面停留在“演示可用”，而不是“运营可用”，因为用户无法在原对象上修正 host、上游地址或证书引用。

## What Changes

- 为 ACG 配置增加最小编辑能力
- 允许控制台把已有对象加载回编辑表单并提交更新
- 让更新后的对象继续复用现有 host 唯一性、Ready 校验和证书绑定规则

## Capabilities

### New Capabilities

- `acg-config-editing`: 定义 ACG 配置在 MVP 阶段的最小编辑语义与控制台交互

### Modified Capabilities

None.

## Impact

- `openspec/changes/acg-config-edit-mvp/*`
- `crates/core`
- `crates/api`
- `crates/ui`
