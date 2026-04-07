## ADDED Requirements

### Requirement: Services page uses a capability-first SPA shell
`/services` 页 SHALL 使用单页应用式能力壳层，并提供左侧一级能力导航栏。

#### Scenario: Left rail exposes top-level capability buttons
- **WHEN** 用户访问 `/services`
- **THEN** 页面必须展示一个左侧导航栏，并以“图标 + 名称”的形式提供例如 `总览 / 策略 / 日志 / 设置` 这类一级能力按钮，而不是直接暴露 ACG、DDP、Insights 为一级项

#### Scenario: Capability label sits below icon
- **WHEN** 用户查看左侧一级能力按钮
- **THEN** 图标必须位于按钮上方，名称必须位于图标下方，而不是使用图标左侧、文字右侧的横向排列

### Requirement: Capability button opens a sliding submenu
服务页一级能力按钮 SHALL 在点击后触发侧滑子菜单，用于展示该能力下的子页面或工作台入口。

#### Scenario: Clicking a capability reveals submenu
- **WHEN** 用户点击某个一级能力按钮
- **THEN** 页面必须展开该能力对应的侧滑子菜单，而不是直接整页跳转

#### Scenario: Sliding submenu is sized for deep navigation
- **WHEN** 页面为某个能力渲染侧滑子菜单
- **THEN** 子菜单必须按十几个二级页面的容量设计，并支持分组、滚动和较长菜单名称

### Requirement: Services shell provides first-round capability groups
第一轮服务页壳层 SHALL 先固定提供 `Overview`、`Policies`、`Logs` 和 `Settings` 四类一级能力。

#### Scenario: First-round capability groups are stable
- **WHEN** 用户首次访问 `/services`
- **THEN** 左侧一级能力区必须至少包含 `Overview`、`Policies`、`Logs` 和 `Settings`

### Requirement: Main content updates in-place from capability submenu selection
服务页主内容区 SHALL 随能力子菜单选择在页内切换，而不是把 `/services` 重新当成普通多页列表。

#### Scenario: Submenu selection changes main panel
- **WHEN** 用户点击侧滑子菜单中的某一项
- **THEN** 主内容区必须在当前页面内更新为对应内容，并保留同一能力壳层

### Requirement: Capability shell state is deep-linkable
服务页当前选中的能力与子菜单 SHALL 可通过 URL 状态表达，便于刷新和分享。

#### Scenario: URL preserves active capability and section
- **WHEN** 用户选中某个能力和子菜单项
- **THEN** URL 必须能够表达当前 `capability` 与 `section` 状态，并在刷新后恢复同一视图
