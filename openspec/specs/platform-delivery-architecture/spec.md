## Purpose

定义项目长期正式主线的交付结构、共享契约边界和宿主适配边界。

## Requirements

### Requirement: Long-term platform architecture is centered on core and shared service contract
系统的长期正式主线 SHALL 以 `core` 作为能力本体，以 `api` 作为共享服务 contract。

#### Scenario: Shared contract sits between product surfaces and core
- **WHEN** 正式交付面需要使用系统能力
- **THEN** 它们必须通过共享 `api` contract 工作，而不是直接依赖 `core`

### Requirement: Axum is the formal HTTP carrier of the shared contract
`axum` SHALL 作为共享 `api` contract 的正式 HTTP 承载层。

#### Scenario: HTTP carrier remains distinct from the contract itself
- **WHEN** 开发者描述正式 API 体系
- **THEN** 必须区分 `api` 作为 contract 与 `axum` 作为承载实现

### Requirement: Web is the formal product frontend and desktop packages it
`web` SHALL 被视为唯一正式产品前端；`desktop` SHALL 被视为该前端的桌面打包/容器层。

#### Scenario: Formal web uses shared contract
- **WHEN** 正式 Web 前端请求系统能力
- **THEN** 它必须通过共享 `api` contract 访问后端

#### Scenario: Desktop packages the formal web frontend
- **WHEN** 开发者描述 `desktop` 的长期角色
- **THEN** 它必须被理解为 `web` 的 Tauri 打包/容器层，而不是另一套并列产品前端

### Requirement: Desktop is carried by Tauri
`desktop` SHALL 以 `Tauri` 作为围绕 `web` 的正式桌面壳层与打包容器实现。

#### Scenario: Desktop shell is implemented with Tauri
- **WHEN** 开发者描述桌面相关能力的技术承载
- **THEN** 必须将 `Tauri` 视为围绕 `web` 的桌面壳层与生命周期容器

### Requirement: FFI is a host adapter boundary
`ffi` SHALL 被定义为宿主适配边界，而不是另一套独立后端。

#### Scenario: FFI may expose service capabilities
- **WHEN** 宿主需要统一服务能力
- **THEN** `ffi` 可以复用 `api/axum` 提供的服务暴露能力

#### Scenario: FFI may adapt local core capabilities
- **WHEN** 宿主需要本地直接能力
- **THEN** `ffi` 可以直接适配 `core` 的本地能力，而不必强制 HTTP 化
