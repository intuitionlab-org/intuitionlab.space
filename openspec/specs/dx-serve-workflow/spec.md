## Purpose

记录 Dioxus `dx serve` 已退出正式第一方开发主线，以及迁移后的正式运行入口。

## Requirements

### Requirement: DX serve workflow is retired from the formal platform path
项目 SHALL 不再将 Dioxus `dx serve` 视为正式第一方开发与交付入口。

#### Scenario: Formal development entrypoints use API, web, and desktop runtimes
- **WHEN** 开发者启动正式开发链路
- **THEN** 它必须使用独立的 API 服务入口、`web/` Next.js 前端入口，以及 `desktop/` Tauri 壳层入口

### Requirement: Formal frontend assets no longer depend on the Dioxus asset system
正式 Web 前端 SHALL 使用 `web/` 中的 Next.js 资源与样式构建链路，而不是继续依赖 Dioxus 资产系统。

#### Scenario: Web assets come from the Next.js frontend runtime
- **WHEN** 开发者构建或运行正式 Web 前端
- **THEN** 静态资源与样式必须来自 `web/` 的 Next.js 工程，而不是来自 Dioxus fullstack runtime
