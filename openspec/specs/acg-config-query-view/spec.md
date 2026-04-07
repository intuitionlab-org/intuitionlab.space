## Purpose

定义 ACG 配置的组装读模型与 adapter 复用要求。

## Requirements

### Requirement: ACG config view includes upstream summary
ACG 的配置读模型 SHALL 提供其关联 upstream target 的摘要，而不是只暴露裸写模型。

#### Scenario: Config view includes upstream context
- **WHEN** 系统返回一条 ACG 配置给 adapter 层
- **THEN** 结果必须包含该配置关联的 upstream target 摘要

### Requirement: Adapters reuse the same ACG assembled view
面向 ACG 配置的 adapter 层 SHALL 复用同一份组装读模型，而不是各自重复 join 逻辑。

#### Scenario: HTTP contract uses core query view
- **WHEN** HTTP 层返回 ACG 配置列表或详情
- **THEN** 它必须消费 `core` 提供的组装读模型
