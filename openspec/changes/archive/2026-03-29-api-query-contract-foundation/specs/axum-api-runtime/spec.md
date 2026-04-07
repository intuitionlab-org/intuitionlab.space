## ADDED Requirements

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
