## Purpose

定义 ACG MVP 阶段的最小发布语义与状态流转规则。

## Requirements

### Requirement: ACG status is operational, not decorative
ACG 的状态 SHALL 表达最小可操作的发布语义，而不是只作为静态字段展示。

#### Scenario: Draft can become Ready after validation
- **WHEN** 用户尝试将 Draft 配置标记为 Ready
- **THEN** 系统必须先执行最小可交付校验，校验通过后才允许转换

#### Scenario: Ready can be disabled
- **WHEN** 用户决定临时停用一条 Ready 配置
- **THEN** 系统必须允许其进入 Disabled 状态

#### Scenario: Disabled can return to Ready
- **WHEN** 用户重新启用一条 Disabled 配置
- **THEN** 系统必须重新执行最小校验后允许其回到 Ready

### Requirement: Invalid transitions are rejected
ACG 的 MVP SHALL 拒绝不允许的状态流转。

#### Scenario: Unsupported transition is rejected
- **WHEN** 用户请求一个未定义的状态流转
- **THEN** 系统必须拒绝该操作

### Requirement: Console exposes release actions
ACG 控制台 SHALL 提供最小的“就绪 / 停用”操作入口。

#### Scenario: Config card exposes status action
- **WHEN** 用户查看配置列表
- **THEN** 系统必须根据当前状态展示可执行的最小状态流转动作
