## ADDED Requirements

### Requirement: ACG models application entrypoints as controllable objects
应用控制网关 SHALL 将应用入口、上游目标和路径策略作为独立可管理对象建模，而不是只把它们压缩成单条配置记录。

#### Scenario: Entrypoint configuration separates ingress, upstream and policy concerns
- **WHEN** 用户定义一个新的应用入口
- **THEN** 系统必须能分别表达入口标识、上游目标和策略语义

### Requirement: ACG supports delivery-oriented validation
应用控制网关 SHALL 在用户把配置交给真实网关系统前，提供基本的可交付性校验。

#### Scenario: Invalid upstream or slug is rejected
- **WHEN** 用户提交不合法的入口标识或上游目标
- **THEN** 系统必须在控制面阶段拒绝该配置

#### Scenario: Route policy conflict is surfaced
- **WHEN** 两条配置在同一作用域中存在明显冲突
- **THEN** 系统必须向用户显式暴露冲突，而不是静默接受

### Requirement: ACG organizes objects by environment and release intent
应用控制网关 SHALL 支持按环境、分组或发布意图组织入口配置，而不是把所有配置放在一个无上下文列表中。

#### Scenario: Entrypoints can be scoped for different rollout contexts
- **WHEN** 用户为不同环境或不同应用阶段管理入口
- **THEN** 系统必须能表达这些配置属于不同的交付上下文
