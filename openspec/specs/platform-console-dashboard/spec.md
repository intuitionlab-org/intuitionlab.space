## Purpose

定义平台级控制台首页应提供的工作台化体验，包括操作焦点、服务脉搏与最近活动。

## Requirements

### Requirement: Console home provides operational focus
平台控制台首页 SHALL 提供一个面向操作的焦点区，帮助用户理解当前平台状态并直接进入最重要的下一步动作，而不是只展示服务列表。

#### Scenario: Console home shows current focus and quick actions
- **WHEN** 用户访问 `/console`
- **THEN** 页面必须同时展示当前焦点说明和至少两个可直接进入的快捷动作入口

### Requirement: Console home summarizes service pulse
平台控制台首页 SHALL 为每个服务提供统一可扫描的状态摘要，至少包含服务状态、关键数量和下一步入口；在静态导出场景下，这些摘要必须在运行期回补当前状态。

#### Scenario: Service pulse reflects platform services
- **WHEN** 页面渲染控制台首页
- **THEN** 每个已注册服务都必须显示状态、关键计数和进入对应控制台的入口

#### Scenario: Console pulse hydrates after static export boot
- **WHEN** 控制台首页以静态导出形式启动且 live API 可达
- **THEN** 服务 pulse 必须在 hydration 后更新为当前 summary，而不是保留构建期占位状态

### Requirement: Console home shows recent activity from current resources
平台控制台首页 SHALL 基于现有 ACG 配置和 DDP 资源生成最近活动视图，用于表达近期系统变更。

#### Scenario: Recent activity includes latest ACG and DDP records
- **WHEN** 平台中存在 ACG 配置或 DDP 资源
- **THEN** 控制台首页必须展示按时间排序的最近活动条目，并标明来源服务与关键标识

#### Scenario: Empty activity state is explicit
- **WHEN** 平台中还没有任何 ACG 配置和 DDP 资源
- **THEN** 控制台首页必须展示明确的空状态说明，而不是留白

### Requirement: Home page preserves console continuity
官网首页 SHALL 提供清晰的控制台入口层，让用户能够从服务理解自然进入操作面。

#### Scenario: Home page exposes direct console entry
- **WHEN** 用户访问首页
- **THEN** 页面必须展示至少一个面向控制台的入口区块，并能直接跳转到平台控制台或服务控制台
