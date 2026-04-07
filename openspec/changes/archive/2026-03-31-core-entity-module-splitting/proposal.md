## Why

`crates/core/src/entity.rs` 现在同时承载 insights、ACG、DDP 的实体定义，已经成为另一个横向聚集的大文件。继续把新对象堆在这里，会让领域边界越来越模糊，也会抬高后续审查和演进成本。

## What Changes

- 将 `core/entity.rs` 按领域拆分为独立子模块
- 保持 `core` 对外导出的实体类型名称稳定
- 将仅属于特定领域的枚举与输入模型放回对应模块

## Capabilities

### New Capabilities

- `core-entity-domain-boundaries`: 定义 core 实体模型的领域模块边界与稳定导出面

### Modified Capabilities

None.

## Impact

- `openspec/changes/core-entity-module-splitting/*`
- `crates/core`
