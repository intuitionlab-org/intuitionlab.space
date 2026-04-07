## Why

`core/service.rs` 已经承载了 insights、ACG、DDP 以及一批共享辅助逻辑，文件体量和职责都明显超出合理边界。继续把新对象和规则堆进同一个文件，会让 core 的演进成本和审查成本持续上升。

## What Changes

- 将 `core/service.rs` 按领域拆分为独立子模块
- 保持 `core` 对外导出的 service API 名称稳定
- 将仅用于特定领域的辅助函数和测试收回到对应模块中

## Capabilities

### New Capabilities

- `core-service-domain-boundaries`: 定义 core service 用例的领域模块边界与稳定导出面

### Modified Capabilities

None.

## Impact

- `openspec/changes/core-service-module-splitting/*`
- `crates/core`
