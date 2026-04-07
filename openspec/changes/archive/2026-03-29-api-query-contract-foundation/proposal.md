## Why

当前 `api` 已经具备正式错误 envelope 和稳定 route contract，但面向列表/查询的接口仍停留在“裸数组 + 临时 summary DTO”的阶段。继续扩展 ACG、DDP 和平台控制台之前，需要先把分页、筛选、排序和聚合摘要收敛成共享 query contract，否则 `web`、`desktop` 和后续消费者会被迫为每条列表接口各写一套解析与状态逻辑。

## What Changes

- **BREAKING** 为正式列表接口引入共享 collection query contract，统一分页、筛选、排序和 applied-query 语义
- **BREAKING** 为正式列表接口引入共享 collection response envelope，替代当前直接返回裸数组的方式
- 为需要运营视角的列表接口定义可选 aggregate summary 语义，避免继续在平台页中手工拼接统计字段
- 将 `axum` carrier、共享 `api` DTO 和正式 Web client 调整到同一套查询 contract 上

## Capabilities

### New Capabilities
- `api-collection-query-contract`: 定义共享分页、筛选、排序与聚合摘要的 query/request/response contract

### Modified Capabilities
- `axum-api-runtime`: 列表类 HTTP 接口改为接受正式 query contract，并返回共享 collection envelope

## Impact

- `crates/api`: 新增 query DTO、page/envelope DTO、aggregate summary DTO
- `crates/http`: 列表路由的 query 提取、response mapping 和测试
- `web/lib` 与相关页面：统一消费 collection envelope，而不是依赖裸数组
- OpenSpec 主 specs：补充正式 collection query contract，并更新 `axum-api-runtime`
