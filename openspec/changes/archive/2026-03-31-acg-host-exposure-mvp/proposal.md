## Why

ACG 当前虽然已经有环境、路径模式和状态，但仍然缺少“入口主机”这一层显式语义。没有主机/域名，入口对象仍然不完整，控制面也难以真正表达应用暴露边界。

## What Changes

- 为 ACG 增加入口主机字段及相关校验
- 在同一环境下对主机进行基础唯一性约束
- 让 UI 和 API 明确展示并管理入口主机

## Capabilities

### New Capabilities

- `acg-host-exposure`: 定义 ACG 入口主机的建模、校验与展示规则

### Modified Capabilities

None.

## Impact

- `openspec/changes/acg-host-exposure-mvp/*`
- `crates/core`
- `crates/api`
- `crates/ui`
