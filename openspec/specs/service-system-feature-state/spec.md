## Purpose

定义 system 多页共享状态与页面动作边界。

## Requirements

### Requirement: System pages share feature-scoped state
同一服务域下的 system 页面 SHALL 共享 feature 级状态，而不是各自维持独立列表副本。

#### Scenario: ACG pages read shared feature state
- **WHEN** 用户在 ACG system 页面之间切换
- **THEN** 页面必须读取同一份 ACG feature store

#### Scenario: DDP pages read shared feature state
- **WHEN** 用户在 DDP system 页面之间切换
- **THEN** 页面必须读取同一份 DDP feature store

### Requirement: Pages mutate lists through feature actions
system 页面 SHALL 通过 feature store 动作更新共享列表，而不是在页面中手工散落 `push / retain / replace` 逻辑。

#### Scenario: Create action appends through store
- **WHEN** 用户在 system 页面中创建一个对象
- **THEN** 页面必须通过 feature store 动作更新共享列表

#### Scenario: Delete action removes through store
- **WHEN** 用户在 system 页面中删除一个对象
- **THEN** 页面必须通过 feature store 动作更新共享列表
