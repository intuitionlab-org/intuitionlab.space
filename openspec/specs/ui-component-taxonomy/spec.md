## Purpose

定义 UI 基础组件的共享名词、边界与目录组织方式。

## Requirements

### Requirement: Shared UI component nouns have explicit boundaries
进入基础组件体系的共享名词 SHALL 具有明确边界定义，而不是只停留在命名层面。

#### Scenario: Shared noun defines scope
- **WHEN** 一个组件类别被纳入基础组件体系
- **THEN** 它必须能明确说明自己解决什么问题、又不解决什么问题

#### Scenario: Shared noun defines dependency boundary
- **WHEN** 一个组件类别被纳入基础组件体系
- **THEN** 它必须能明确说明允许依赖哪些层，且不得反向依赖 feature 组件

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

### Requirement: Shared component taxonomy provides a stable implementation guide
UI 基础组件分层 SHALL 具有可读的实现说明，便于开发者判断组件归属。

#### Scenario: Developer reads component taxonomy guide
- **WHEN** 开发者需要决定一个新组件的归属
- **THEN** 仓库中必须存在一份组件分层说明，描述每一层是什么、解决什么、以及不解决什么
