## ADDED Requirements

### Requirement: Formal API runtime is carried by axum
系统 SHALL 提供独立于 UI runtime 的正式 HTTP 服务入口，并由 `axum` 承载共享 `api` contract。

#### Scenario: HTTP service can boot without UI runtime
- **WHEN** 开发者启动正式 API 服务
- **THEN** 服务必须通过独立的 `axum` carrier 暴露共享接口，而不是依赖 Dioxus UI runtime

### Requirement: API contract uses explicit JSON DTO bodies
正式 HTTP 写接口 SHALL 直接接受共享 `api` contract 中定义的 JSON DTO body，而不是依赖 server function 风格的散参数调用。

#### Scenario: Write endpoint accepts DTO body
- **WHEN** 客户端向正式写接口发送 JSON object body
- **THEN** 服务必须按共享 DTO 解析输入，并返回正式 response envelope 或 DTO 结果

### Requirement: API transport stays separate from contract
系统 SHALL 将共享 `api` contract 与其 `axum` transport 实现分开组织。

#### Scenario: Contract crate is transport-free
- **WHEN** 开发者查看共享 `api` crate
- **THEN** 不得再看到 `axum` handler、Dioxus server function 宏或框架绑定错误类型
