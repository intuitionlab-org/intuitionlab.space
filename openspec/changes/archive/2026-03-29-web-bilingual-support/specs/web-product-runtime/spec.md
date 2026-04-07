## MODIFIED Requirements

### Requirement: Web preserves core product entry routes
正式 Web runtime SHALL 提供现有产品的核心入口页面，以承接官网与轻量控制台场景；这些页面必须支持正式多语言文案，而不是只存在英文版本。

#### Scenario: Core product routes remain available
- **WHEN** 用户访问 `/`、`/services` 或 `/console`
- **THEN** 系统必须返回由正式 Web runtime 承载的页面，而不是依赖过渡 UI runtime

#### Scenario: Core routes can render bilingual product copy
- **WHEN** 用户在正式前端切换中英文
- **THEN** 首页、服务页、控制台页和洞察页必须切换到对应语言文案
