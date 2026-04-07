## Purpose

定义 core 实体模型的领域模块边界与稳定导出面。

## Requirements

### Requirement: Core entity types are grouped by domain
`core` 的实体类型 SHALL 按领域模块组织，而不是长期堆叠在单一大文件中。

#### Scenario: ACG entities live in dedicated module
- **WHEN** 开发者查看 ACG 相关实体
- **THEN** 这些类型必须位于独立的 ACG entity 模块中

#### Scenario: DDP entities live in dedicated module
- **WHEN** 开发者查看 DDP 相关实体
- **THEN** 这些类型必须位于独立的 DDP entity 模块中

### Requirement: Core public entity API remains stable after slicing
entity 模块切片后，`core` 对外导出的实体类型名 SHALL 保持稳定。

#### Scenario: Existing callers keep using same exported types
- **WHEN** 外部层使用现有实体类型
- **THEN** 它们不应因为内部切片而改变公开类型名
