## MODIFIED Requirements

### Requirement: Web preserves core product entry routes
正式 Web runtime SHALL 提供现有产品的核心入口页面，以承接官网与轻量控制台场景。

#### Scenario: Core product routes remain available
- **WHEN** 用户访问 `/`、`/services` 或 `/console`
- **THEN** 系统必须返回由正式 Web runtime 承载的页面，而不是依赖过渡 UI runtime

#### Scenario: Core routes can render bilingual product copy
- **WHEN** 用户在正式前端切换中英文
- **THEN** 首页、服务页、控制台页和洞察页必须切换到对应语言文案

#### Scenario: Home route acts as formal website entry
- **WHEN** 用户访问 `/`
- **THEN** 首页必须作为正式官网入口页渲染，而不是继续停留在运行态摘要卡片页

#### Scenario: Services route acts as SPA capability shell
- **WHEN** 用户访问 `/services`
- **THEN** 服务页必须作为正式单页能力壳层渲染，并包含左侧一级能力导航、侧滑子菜单和主内容区
