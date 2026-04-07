## Purpose

定义 ACG 上游目标对象、引用关系与最小控制台管理流程。

## Requirements

### Requirement: ACG upstream target is a first-class object
ACG 的上游目标 SHALL 作为独立对象被建模和管理，而不是只作为配置中的裸地址字符串存在。

#### Scenario: Upstream target is recorded independently
- **WHEN** 用户创建一个新的 ACG 上游目标
- **THEN** 系统必须独立记录该对象

### Requirement: ACG config references an existing upstream target
ACG 配置 SHALL 引用一个已存在的 upstream target，而不是直接保存裸地址。

#### Scenario: Config is created with upstream reference
- **WHEN** 用户创建一条新的 ACG 配置
- **THEN** 系统必须记录其引用的 upstream target

#### Scenario: Unknown upstream target is rejected
- **WHEN** 用户提交一个不存在的 upstream target 标识
- **THEN** 系统必须拒绝该配置

### Requirement: Referenced upstream target cannot be deleted
被 ACG 配置引用的 upstream target SHALL 受到最小引用保护。

#### Scenario: Deleting referenced upstream target is rejected
- **WHEN** 用户尝试删除一个仍被配置引用的 upstream target
- **THEN** 系统必须拒绝该删除操作

### Requirement: Console exposes upstream target management
ACG 控制台 SHALL 提供独立的 upstream target 管理页，并允许配置页基于该对象进行选择。

#### Scenario: Console includes upstream page
- **WHEN** 用户进入 ACG 控制台
- **THEN** 系统必须提供独立的 upstream target 管理页

#### Scenario: Config form selects upstream target
- **WHEN** 用户在配置页录入或编辑一条 ACG 配置
- **THEN** 表单必须允许其选择一个已存在的 upstream target
