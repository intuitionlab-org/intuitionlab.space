## Purpose

定义正式 `web/` 交付面在 `Next.js` 下的运行边界、API 消费方式与核心入口路由。

## Requirements

### Requirement: Formal web runtime lives in Next.js
系统 SHALL 以 `web/` 目录中的 `Next.js` 工程作为唯一正式产品前端；桌面形态只是该前端的 Tauri 打包结果。

#### Scenario: Web entry is provided by Next.js app
- **WHEN** 开发者启动正式 Web 前端
- **THEN** 前端必须由 `web/` 中的 Next.js runtime 提供，而不是由 Rust UI runtime 提供

#### Scenario: Desktop packages the same formal web runtime
- **WHEN** 开发者查看桌面形态
- **THEN** 它必须被理解为 `web/` 正式前端的桌面打包结果，而不是第二套并列前端

#### Scenario: Web runtime includes real shadcn consumption
- **WHEN** 开发者检查正式 Web 的共享组件与入口页面
- **THEN** 必须能看到 `shadcn` 基础组件被真实消费，而不是只有手写 Tailwind primitive

### Requirement: Web consumes system capability through HTTP API
正式 Web 前端 SHALL 通过显式 HTTP client 使用共享 `api` contract，而不是直接调用 Rust 函数或 server function。

#### Scenario: Web calls API over HTTP
- **WHEN** Web 页面请求系统能力
- **THEN** 调用必须通过正式 HTTP API 完成，并支持显式的 base URL 配置

#### Scenario: Static export recovers live summary at runtime
- **WHEN** 正式 Web 前端以静态导出形式运行
- **THEN** summary、banner 和 pulse 相关视图必须在 hydration 后通过正式 HTTP API 恢复当前运行期状态

### Requirement: Web preserves core product entry routes
正式 Web runtime SHALL 提供现有产品的核心入口页面，以承接官网与轻量控制台场景。

#### Scenario: Core product routes remain available
- **WHEN** 用户访问 `/`、`/services` 或 `/console`
- **THEN** 系统必须返回由正式 Web runtime 承载的页面，而不是依赖过渡 UI runtime

#### Scenario: Core routes can render bilingual product copy
- **WHEN** 用户在正式前端切换中英文
- **THEN** 首页、服务页、控制台页和洞察页必须切换到对应语言文案
