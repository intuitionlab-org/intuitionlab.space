## Purpose

定义 ACG 入口主机的建模、校验与展示规则。

## Requirements

### Requirement: ACG entry includes host exposure
ACG 的入口对象 SHALL 显式记录入口主机，而不是只依赖 slug 隐含表达。

#### Scenario: Entry records host
- **WHEN** 用户创建一个新的 ACG 入口
- **THEN** 系统必须记录其主机字段

### Requirement: Host is unique within an environment
ACG 的入口主机 SHALL 在同一环境中保持唯一。

#### Scenario: Duplicate host in same environment is rejected
- **WHEN** 用户在同一环境中创建重复主机
- **THEN** 系统必须拒绝该配置

### Requirement: Console exposes host as first-class field
ACG 控制台 SHALL 在表单和对象卡片中显式展示入口主机。

#### Scenario: Form captures host
- **WHEN** 用户访问 ACG 配置页
- **THEN** 表单必须包含主机输入字段

#### Scenario: Card displays host
- **WHEN** 页面渲染 ACG 配置卡片
- **THEN** 卡片必须展示入口主机
