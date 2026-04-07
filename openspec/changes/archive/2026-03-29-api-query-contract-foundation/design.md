## Context

当前正式 API 已经完成了 contract/carrier 拆分，并具备共享错误 envelope，但列表型接口仍存在两个结构问题：

- ACG、DDP 等列表接口直接返回裸数组，缺少统一分页、排序和筛选 contract
- 平台与 Web 控制台如果继续深化，将不得不为每条列表接口单独维护 query 字段、默认值和统计摘要解释逻辑

随着正式 `web/` 和 `desktop/` 已经进入主线，这类“列表接口各自为政”的成本会被前端状态、路由缓存和控制台工作台持续放大，因此需要在 `api` 层先把 collection query contract 正式化。

## Goals / Non-Goals

**Goals:**

- 在 `crates/api` 中定义共享 collection query/request/response contract
- 统一分页、排序、筛选与 applied query 的表达方式
- 为列表接口提供可选 aggregate summary 语义，避免继续散落独立 summary DTO
- 让 `axum` carrier 与正式 Web client 建立在同一套 collection envelope 之上

**Non-Goals:**

- 不在本 change 中引入全文检索、复杂 DSL 或任意布尔表达式查询语言
- 不在本 change 中重做 `platform summary` 首页聚合模型
- 不在本 change 中把所有列表接口一次性推进到数据库级优化；先统一 contract，再按服务逐步深化实现

## Decisions

### 1. 在 `api` 中定义共享 collection contract，而不是让每个接口各自塑形

本 change 会在 `crates/api` 中引入共享 collection query 与 collection response DTO，作为所有正式列表接口的共同语言。

这样做的原因：

- `api` 是共享 service contract，分页/筛选/排序属于 contract 级关注点
- `web`、`desktop` 和任何后续消费者都能围绕同一套 DTO 工作
- 可以避免在 `http` carrier 或前端页面中重复定义 page metadata 和 applied-query 语义

备选方案：

- 继续让每条接口返回自定义数组和字段：短期省事，但会持续放大消费者分歧

### 2. 继续使用 GET + query string 作为正式列表 transport

正式列表接口继续使用 `GET` 路由和 query string，由 `axum` 负责提取并映射到共享 query DTO。

这样做的原因：

- 保持正式 HTTP contract 的可缓存、可链接、可调试特性
- 避免为了分页筛选过早引入 `POST /search` 这类 transport 特化设计
- 与 Next.js 路由状态和控制台 URL 同步更加自然

备选方案：

- 使用 JSON body 查询：表达力更强，但会损失列表路由最有价值的可链接性

### 3. 共享 response envelope 固定为 `items + page + query + summary?`

正式列表响应统一为共享 envelope：

- `items`: 当前页数据
- `page`: 当前页元数据与 total
- `query`: 实际生效的 query 条件
- `summary`: 可选的类型化 aggregate facts

这样做的原因：

- `items` 与分页元数据分离后，前端状态管理更稳定
- `applied query` 能明确服务端默认值和规范化结果
- `summary` 作为可选字段，可以承接运营视角的附加事实，而不必再并行维护第二套概览 DTO

备选方案：

- 仅返回 `items + total`：信息不足，无法表达默认 query 和 summary
- 每个接口各自定义 envelope：会再次破坏共享 contract

### 4. 筛选条件采用“共享骨架 + 服务级类型化字段”的方式

共享 contract 负责 pagination/sort 等通用骨架；具体筛选字段由服务级 query DTO 在共享骨架之上扩展。

这样做的原因：

- 通用 contract 保持稳定，不被某个领域对象绑死
- ACG/DDP 仍能定义各自的状态、环境、协议、标签等类型化筛选语义
- 比起字符串 map，更适合 Rust DTO、HTTP 提取和前端类型系统

备选方案：

- 使用统一字符串 map：灵活，但会丢失 schema、校验和类型约束

## Risks / Trade-offs

- [列表接口 response shape 变为 breaking change] → 先统一 Web client，再按路由逐步切换 smoke 与页面消费
- [不同服务的筛选字段差异较大] → 共享 contract 只承载骨架，服务级字段保持独立 DTO
- [total 和 aggregate summary 会增加查询成本] → 先允许简单实现，后续按服务分别优化
- [前端可能短期同时兼容旧数组和新 envelope] → 通过集中 `web/lib` API client 适配，把兼容逻辑限定在共享入口

## Migration Plan

1. 在 `crates/api` 中定义共享 collection query/response DTO 和错误映射约束
2. 先改造 `axum` 列表接口与对应 HTTP 测试，保证正式 carrier 使用新 contract
3. 更新 `web/lib` 与受影响页面，统一消费 collection envelope
4. 扩展 smoke 与回归测试，覆盖分页、筛选和 validation error 路径
5. 视稳定情况再将更复杂的 aggregate summary 推进到具体服务页

回滚策略：

- 若 rollout 中出现前端或 smoke 回归，可暂时在 `web/lib` 保留新旧响应兼容层
- 不回退到“每个列表接口自由塑形”的模式

## Open Questions

- `platform summary` 是否最终也要切换到共享 collection/aggregate contract，还是继续作为独立概览接口保留
- 第一批 rollout 是否仅覆盖 ACG/DDP 列表页，还是同时纳入 insights 列表
