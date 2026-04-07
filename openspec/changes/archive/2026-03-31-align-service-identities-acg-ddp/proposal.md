## Why

当前项目已经在产品表面采用“应用控制网关”和“欺骗防御平台”这组正式命名，但代码、路由、HTTP contract、smoke 脚本与文档仍混用 `gateway/deception`。这种内外不一致会持续污染后续设计与实现，也会让新服务扩展缺少清晰的命名规则。

## What Changes

- 将服务的规范内部标识统一为 `acg` 与 `ddp`，替代 `gateway` 与 `deception`
- 将 UI feature、页面路由、服务目录与控制台导航统一到新的规范标识
- 将 API 路径与 server function 命名同步到 `acg/ddp`，并将创建接口统一为 DTO JSON 输入
- 更新 README、smoke 脚本与 OpenSpec 变更文档，消除旧命名残留

## Capabilities

### New Capabilities

- `service-identity-contract`: 规定平台服务在 UI、HTTP contract、脚本与文档中的规范内部标识与资源路径

### Modified Capabilities

None.

## Impact

- `crates/core`
- `crates/api`
- `crates/ui`
- `scripts/smoke-platform.sh`
- `README.md`
- `openspec/changes/*`
