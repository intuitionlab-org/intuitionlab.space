## ADDED Requirements

### Requirement: Formal web runtime lives in Next.js
系统 SHALL 以 `web/` 目录中的 `Next.js` 工程作为正式 Web 交付面。

#### Scenario: Web entry is provided by Next.js app
- **WHEN** 开发者启动正式 Web 前端
- **THEN** 前端必须由 `web/` 中的 Next.js runtime 提供，而不是由 Rust UI runtime 提供

### Requirement: Web consumes system capability through HTTP API
正式 Web 前端 SHALL 通过显式 HTTP client 使用共享 `api` contract，而不是直接调用 Rust 函数或 server function。

#### Scenario: Web calls API over HTTP
- **WHEN** Web 页面请求系统能力
- **THEN** 调用必须通过正式 HTTP API 完成，并支持显式的 base URL 配置

### Requirement: Web preserves core product entry routes
正式 Web runtime SHALL 提供现有产品的核心入口页面，以承接官网与轻量控制台场景。

#### Scenario: Core product routes remain available
- **WHEN** 用户访问 `/`、`/services` 或 `/console`
- **THEN** 系统必须返回由正式 Web runtime 承载的页面，而不是依赖过渡 UI runtime
