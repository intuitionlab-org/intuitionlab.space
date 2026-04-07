## Purpose

定义 DDP MVP 阶段的交互事件对象、状态与最小运营闭环。

## Requirements

### Requirement: DDP event model links observations to assets
DDP 的 MVP SHALL 允许把交互事件关联到已存在的欺骗资源，而不是让事件脱离资源独立存在。

#### Scenario: Event references an existing asset
- **WHEN** 用户创建一条 DDP 事件
- **THEN** 系统必须要求其关联到已存在的资源标识

### Requirement: DDP event model includes phase, risk and status
DDP 的 MVP 事件对象 SHALL 至少包含攻击阶段、风险等级和处理状态。

#### Scenario: Event captures operational context
- **WHEN** 用户记录一次资源触发事件
- **THEN** 系统必须允许记录攻击阶段、风险等级和当前处理状态

### Requirement: DDP console exposes event workspace
DDP 控制台 SHALL 提供事件页面，用于查看和创建事件记录。

#### Scenario: DDP console has event page
- **WHEN** 用户访问 DDP 控制台
- **THEN** 系统必须存在专门的事件页而不是只在资源页中隐含事件能力

### Requirement: DDP overview reflects event loop
DDP 总览页 SHALL 反映资源之外的事件闭环摘要。

#### Scenario: Overview shows event summary
- **WHEN** 平台中存在事件记录
- **THEN** 总览页必须展示事件数量或处理状态等摘要
