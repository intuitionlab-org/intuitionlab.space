## Purpose

定义正式列表接口共享的分页、筛选、排序与 collection envelope contract。

## Requirements

### Requirement: Shared collection query DTOs standardize pagination and sort semantics
系统 SHALL 在共享 `api` contract 中定义正式 collection query DTO，用于统一分页与排序语义。

#### Scenario: Collection query carries page and sort intent
- **WHEN** 客户端请求列表类接口
- **THEN** 它必须能够通过共享 query DTO 明确表达页码、页尺寸与排序意图，而不是依赖各接口自行发明字段

### Requirement: Collection query DTOs allow typed service-level filters
系统 SHALL 允许正式列表接口在共享 query contract 上附加类型化筛选条件，而不是退回到无结构字符串约定。

#### Scenario: Service query adds typed filters
- **WHEN** ACG 或 DDP 列表接口需要暴露状态、环境、协议或标签等筛选条件
- **THEN** 这些条件必须以共享 contract 中可序列化、可校验的类型表达

### Requirement: Shared collection responses use a common envelope
系统 SHALL 在共享 `api` contract 中定义正式 collection response envelope，统一返回 items、pagination metadata 与 applied query。

#### Scenario: List endpoint returns structured collection response
- **WHEN** 正式列表接口返回结果
- **THEN** 响应必须通过共享 envelope 返回 items、分页元数据以及实际生效的查询条件，而不是直接返回裸数组

### Requirement: Collection responses can expose typed aggregate summaries
系统 SHALL 允许正式 collection response 在不破坏共享 envelope 结构的前提下附带类型化 aggregate summary。

#### Scenario: List endpoint includes summary facts
- **WHEN** 列表页需要同时展示总数、状态分布或其他运营摘要
- **THEN** 接口必须能够在共享 collection envelope 中返回对应的 summary 字段，而不是再拼接一份独立 summary DTO

### Requirement: Query validation failures use the formal API error envelope
系统 SHALL 继续通过正式 `ApiErrorEnvelope` 表达 collection query 的校验失败。

#### Scenario: Invalid query returns validation envelope
- **WHEN** 客户端提交非法分页、排序或筛选条件
- **THEN** 接口必须返回正式 validation error envelope，而不是裸字符串或 transport-specific 错误
