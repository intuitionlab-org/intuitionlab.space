## Why

ACG 现在已经有了入口主机，但如果没有最小证书引用语义，生产环境的对外入口仍然不够像真实接入治理对象。继续推进前，需要先把 host 与证书绑定关系纳入控制面。

## What Changes

- 为 ACG 增加可选的 `certificate_ref`
- 对 production 外部入口的 Ready 状态引入最小证书绑定校验
- 在 UI 中展示和录入证书引用

## Capabilities

### New Capabilities

- `acg-certificate-binding`: 定义 ACG 在 MVP 阶段的最小证书绑定语义与校验

### Modified Capabilities

None.

## Impact

- `openspec/changes/acg-certificate-binding-mvp/*`
- `crates/core`
- `crates/api`
- `crates/ui`
