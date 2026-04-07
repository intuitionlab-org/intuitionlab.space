## Purpose

定义服务对象列表的分组展示、卡片信息密度和页面级操作反馈。

## Requirements

### Requirement: ACG configs are grouped by path mode
ACG 配置页 SHALL 按路径策略对配置对象进行分组展示，至少区分“剥离前缀”和“保留前缀”。

#### Scenario: ACG list renders grouped sections
- **WHEN** 用户访问 ACG 配置页且页面中存在配置对象
- **THEN** 页面必须按路径策略展示分组标题和对应对象列表

### Requirement: DDP resources are grouped by protocol
DDP 资源页 SHALL 按协议对资源对象进行分组展示。

#### Scenario: DDP list renders protocol groups
- **WHEN** 用户访问 DDP 资源页且页面中存在资源对象
- **THEN** 页面必须按协议展示分组标题和对应对象列表

### Requirement: Object cards expose scan-friendly facts
服务对象卡片 SHALL 以可扫描方式展示关键事实，而不是只依赖普通描述文本。

#### Scenario: ACG card exposes host and mode
- **WHEN** 页面渲染 ACG 配置卡片
- **THEN** 卡片必须展示 slug、上游主机和路径策略等关键事实

#### Scenario: DDP card exposes protocol and profile
- **WHEN** 页面渲染 DDP 资源卡片
- **THEN** 卡片必须展示协议、接入标识和响应画像等关键事实

### Requirement: Operation pages provide page-level feedback
服务操作页 SHALL 在创建或删除对象后提供统一的页面级反馈。

#### Scenario: Create operation updates feedback banner
- **WHEN** 用户成功创建或创建失败
- **THEN** 页面必须展示明确的成功或失败反馈条

#### Scenario: Delete operation updates feedback banner
- **WHEN** 用户删除对象成功或失败
- **THEN** 页面必须展示明确的删除结果反馈条
