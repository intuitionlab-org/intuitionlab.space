## REMOVED Requirements

### Requirement: DX serve workflow is operational
**Reason**: Dioxus `dx serve` 不再是正式第一方开发与交付入口；正式主线已切换到 `axum + Next.js + Tauri`。
**Migration**: 使用独立的 API 服务入口与 `web/` Next.js 开发入口；桌面开发通过 `desktop/` Tauri 壳层完成。

### Requirement: Static stylesheet uses Dioxus asset system where needed
**Reason**: 正式 Web 运行时不再依赖 Dioxus 资产系统。
**Migration**: 使用 `web/` 中的 Next.js 前端资源与样式构建链路。

### Requirement: Router avoids duplicate asset mount
**Reason**: 正式 HTTP carrier 不再通过 Dioxus 资产路由挂载页面和静态资源。
**Migration**: 在独立 `axum` carrier 与 Next.js runtime 中分别处理 API 与前端资源入口。
