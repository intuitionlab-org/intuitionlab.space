## ADDED Requirements

### Requirement: Shared UI component nouns have explicit boundaries
进入基础组件体系的共享名词 SHALL 具有明确边界定义，而不是只停留在命名层面。

#### Scenario: Shared noun defines scope
- **WHEN** 一个组件类别被纳入基础组件体系
- **THEN** 它必须能明确说明自己解决什么问题、又不解决什么问题

### Requirement: Base UI components are organized by abstraction layer
基础组件 SHALL 按抽象层组织，而不是长期堆叠在单一扁平目录中。

#### Scenario: Components are grouped by layer
- **WHEN** 开发者查看基础组件目录
- **THEN** 组件必须按 `primitive / feedback / shell / pattern` 这类抽象层组织

### Requirement: Feature components remain outside the base taxonomy
带明确领域语义的组件 SHALL 留在 feature 层，而不是进入基础组件目录。

#### Scenario: Domain-specific form stays in feature layer
- **WHEN** 一个组件明显表达 ACG 或 DDP 的业务语义
- **THEN** 它必须继续留在 `features/*/components` 中
