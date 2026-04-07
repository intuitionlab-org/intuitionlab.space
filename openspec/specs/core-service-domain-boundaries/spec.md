## Purpose

定义 core service 用例的领域模块边界与稳定导出面。

## Requirements

### Requirement: Core service use cases are grouped by domain
`core` 的 service 用例 SHALL 按领域模块组织，而不是长期堆叠在单一大文件中。

#### Scenario: ACG logic lives in dedicated module
- **WHEN** 开发者查看 ACG 相关的 core use case
- **THEN** 这些逻辑必须位于独立的 ACG service 模块中

#### Scenario: DDP logic lives in dedicated module
- **WHEN** 开发者查看 DDP 相关的 core use case
- **THEN** 这些逻辑必须位于独立的 DDP service 模块中

### Requirement: Core public service API remains stable after slicing
service 模块切片后，`core` 对外导出的 use case 名称 SHALL 保持稳定。

#### Scenario: Existing callers keep using same exported functions
- **WHEN** adapter 层或 backend 层调用现有 service use case
- **THEN** 这些调用不应因为模块切片而改变公开函数名
