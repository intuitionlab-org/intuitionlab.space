## Purpose

定义正式 API 运行时如何以 `axum` 承载共享 `api` contract，并保持 contract 与 transport 分离。

## Requirements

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

### Requirement: Collection routes accept the shared query contract
正式 `axum` 列表接口 SHALL 将 HTTP query string 映射到共享 `api` collection query DTO。

#### Scenario: HTTP query parameters map into shared DTOs
- **WHEN** 客户端通过正式 HTTP 列表接口提交分页、排序或筛选参数
- **THEN** `axum` carrier 必须将这些参数提取并映射为共享 `api` query DTO，再交由后端处理

### Requirement: Collection routes return the shared collection envelope
正式 `axum` 列表接口 SHALL 返回共享 collection response envelope，而不是直接返回裸数组。

#### Scenario: HTTP list route returns collection envelope
- **WHEN** 客户端请求正式列表接口
- **THEN** 响应必须返回共享 collection envelope，其中包含 items、pagination metadata 与 applied query

### Requirement: Query validation errors are surfaced through the formal error envelope
正式 `axum` 列表接口 SHALL 将 query contract 校验失败映射到正式 API error envelope。

#### Scenario: Invalid HTTP query yields validation envelope
- **WHEN** 客户端发送非法 query 参数
- **THEN** 接口必须返回正式 validation envelope 与对应 HTTP 400，而不是返回 carrier-specific 错误文本
