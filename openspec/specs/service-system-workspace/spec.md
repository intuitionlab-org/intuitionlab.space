## Purpose

定义服务级 system 页面应如何从骨架页演进为轻量工作台。

## Requirements

### Requirement: Service overview acts as a workspace
每个服务的 overview 页面 SHALL 提供服务级 workspace 体验，而不是只显示统计与普通建议。

#### Scenario: ACG overview exposes workspace focus
- **WHEN** 用户访问 ACG overview
- **THEN** 页面必须展示当前阶段摘要、关键事实和直接操作入口

#### Scenario: DDP overview exposes workspace focus
- **WHEN** 用户访问 DDP overview
- **THEN** 页面必须展示当前阶段摘要、关键事实和直接操作入口

### Requirement: Service operation pages provide starter templates
服务级配置/资源页 SHALL 提供常用模板或原型，帮助用户快速开始第一次创建。

#### Scenario: ACG configs page offers starter templates
- **WHEN** 用户访问 ACG 配置页
- **THEN** 页面必须提供至少两个可点击的配置模板入口，用于预填表单

#### Scenario: DDP resources page offers starter archetypes
- **WHEN** 用户访问 DDP 资源页
- **THEN** 页面必须提供至少两个可点击的资源原型入口，用于预填表单

### Requirement: Service pages summarize current structure from existing records
服务级 system 页面 SHALL 基于现有对象列表生成可扫描的当前结构摘要。

#### Scenario: ACG structure summary reflects configs
- **WHEN** 平台中存在 ACG 配置
- **THEN** ACG 页面必须展示配置数量、关键标识或路径策略等派生摘要

#### Scenario: DDP structure summary reflects resources
- **WHEN** 平台中存在 DDP 资源
- **THEN** DDP 页面必须展示资源数量、协议种类或响应画像等派生摘要
