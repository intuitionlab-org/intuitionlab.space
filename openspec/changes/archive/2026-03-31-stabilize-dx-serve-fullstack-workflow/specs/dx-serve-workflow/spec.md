## ADDED Requirements

### Requirement: DX serve workflow is operational
项目 SHALL 支持通过 `dx serve --package intuitionlab-ui` 启动 Dioxus fullstack 开发环境，并能正常访问首页与样式资源。

#### Scenario: DX serve serves root page
- **WHEN** 开发者运行 `dx serve --package intuitionlab-ui`
- **THEN** 首页请求不得返回 backend proxy 500 错误

#### Scenario: DX serve serves stylesheet
- **WHEN** 开发者运行 `dx serve --package intuitionlab-ui`
- **THEN** `/assets/site.css` 必须可访问，且样式入口应能被正确解析

### Requirement: Static stylesheet uses Dioxus asset system
第一方 UI SHALL 通过 Dioxus 官方资产入口声明主样式资源，而不是依赖手动 `/assets` 路由映射。

#### Scenario: App stylesheet is declared as asset
- **WHEN** 应用渲染主样式入口
- **THEN** 样式资源必须通过 Dioxus 资产声明方式接入

### Requirement: Router avoids duplicate asset mount
服务端路由 SHALL 避免与 Dioxus 内建资产处理重复注册同一路径。

#### Scenario: Asset route does not conflict under dx serve
- **WHEN** server 子进程在 dx serve 环境下启动
- **THEN** 不得因为 `/assets` 路由重复注册而 panic
