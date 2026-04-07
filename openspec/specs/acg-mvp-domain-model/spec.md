## Purpose

定义应用控制网关 MVP 阶段的领域对象、状态和最小业务规则。

## Requirements

### Requirement: ACG entry model includes delivery context
ACG 的 MVP 对象 SHALL 显式表达接入入口的交付上下文，而不是只用名称和 slug 隐含表达。

#### Scenario: Entry includes environment
- **WHEN** 用户创建一个新的 ACG 入口
- **THEN** 系统必须记录其所属环境或交付上下文

### Requirement: ACG path behavior is modeled explicitly
ACG 的路径行为 SHALL 以明确语义建模，而不是只停留在布尔实现细节。

#### Scenario: Path mode distinguishes keep and strip behavior
- **WHEN** 用户定义入口路径策略
- **THEN** 系统必须至少能表达“保留前缀”和“剥离前缀”两种语义

### Requirement: ACG entry has lifecycle state
ACG 的入口对象 SHALL 具有最小生命周期状态，用于表达是否可交付或已停用。

#### Scenario: Entry starts as draft
- **WHEN** 用户新建入口对象
- **THEN** 系统必须能表达其处于草稿态

#### Scenario: Invalid entry cannot become ready
- **WHEN** 入口对象不满足最小校验条件
- **THEN** 系统不得将其标记为可交付状态

### Requirement: ACG detects basic conflicts
ACG 的 MVP SHALL 对最基础的入口冲突进行检测。

#### Scenario: Slug conflict in same environment is rejected
- **WHEN** 用户在同一环境中创建重复的入口标识
- **THEN** 系统必须拒绝该配置
