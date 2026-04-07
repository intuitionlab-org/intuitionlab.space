## Purpose

定义欺骗防御平台 MVP 阶段的领域对象、状态和最小业务规则。

## Requirements

### Requirement: DDP asset model includes operational context
DDP 的 MVP 对象 SHALL 显式表达诱捕资源的部署与运营上下文，而不是只记录协议和入口标识。

#### Scenario: Asset includes deployment zone
- **WHEN** 用户创建一个新的 DDP 资源
- **THEN** 系统必须记录其部署区域或暴露上下文

### Requirement: DDP asset has lifecycle state
DDP 的资源对象 SHALL 具有最小生命周期状态，用于表达是否正在暴露或已经退役。

#### Scenario: Asset starts as draft
- **WHEN** 用户新建资源对象
- **THEN** 系统必须能表达其处于草稿态

#### Scenario: Asset can be retired
- **WHEN** 用户决定停止某条资源暴露
- **THEN** 系统必须能表达其已退役，而不是只能删除

### Requirement: DDP supports tags and grouping semantics
DDP 的 MVP SHALL 支持用标签或等价字段组织资源，便于后续分析和运营。

#### Scenario: Asset can be grouped beyond protocol
- **WHEN** 用户管理多条资源
- **THEN** 系统必须支持除协议外的分组语义

### Requirement: DDP validates minimal uniqueness
DDP 的 MVP SHALL 对最基础的资源唯一性和协议合法性进行检测。

#### Scenario: Duplicate entry slug in same deployment zone is rejected
- **WHEN** 用户在同一部署区域中创建重复入口标识
- **THEN** 系统必须拒绝该资源

#### Scenario: Unsupported protocol is rejected
- **WHEN** 用户创建不受支持的协议类型
- **THEN** 系统必须拒绝该资源
