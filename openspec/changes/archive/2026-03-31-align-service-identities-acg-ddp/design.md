## Context

现有项目已经形成 `core -> api -> ui`、`ffi -> core` 的基础分层，也已经建立 `services/*` 与 `console/*` 的双表面结构。但命名体系还停留在中间态：产品表面使用中文正式名，内部实现却仍采用 `gateway/deception`。这会导致以下问题：

- 服务目录、路由与 API contract 无法形成统一识别规则
- 新增服务时缺少“正式缩写 -> 路由 -> feature 目录 -> API 前缀”的固定模式
- Dioxus server function 与 REST 共享一套 HTTP contract，但创建接口仍采用散参数形式，不利于显式 JSON contract

这次变更是一次跨 `core/api/ui/docs` 的一致性修复，适合用单独 change 收口。

## Goals / Non-Goals

**Goals:**

- 让 `acg` 和 `ddp` 成为项目内唯一规范服务标识
- 让 UI 路由、feature 目录、服务目录元数据与控制台摘要全部使用该标识
- 让 REST API 与 Dioxus server function 共享同样的 DTO JSON 输入模型
- 更新脚本与文档，使回归验证和阅读入口不再暴露旧命名

**Non-Goals:**

- 不引入新的业务能力或真实网关/欺骗执行逻辑
- 不做后向兼容的旧路由保留或重定向层
- 不调整 FFI 的整体模型；仅在必要处保持与 core 命名同步

## Decisions

### 1. 使用 `acg` / `ddp` 作为规范内部标识

使用缩写而不是继续保留 `gateway/deception`，原因是用户已经明确要求正式命名体系收敛，并且 `acg/ddp` 可以稳定映射到：

- feature 目录
- route segment
- service catalog id
- API path prefix

备选方案：

- 继续使用 `gateway/deception`
  这会保留当前不一致状态，后续会持续产生认知负担
- 使用完整英文名
  对当前项目没有额外收益，且路由与模块名更长

### 2. 将 ACG API 资源命名为 `/api/acg/configs`

应用控制网关当前对外暴露的是“配置管理”而不是流量代理本体，因此 API 资源名采用 `configs`。这比 `/api/acg` 更具体，也能和控制台页 `/console/acg/configs` 保持一致。

备选方案：

- `/api/acg`
  过于抽象，难以表达资源集合语义
- 继续使用 `/api/gateways`
  与正式命名体系冲突

### 3. 将 DDP API 资源命名为 `/api/ddp/resources`

欺骗防御平台当前最小可用对象是资源条目，使用 `resources` 可以准确反映系统现状，也便于未来继续向分析、流量、策略等子资源扩展。

### 4. 创建接口使用与 DTO 对齐的扁平 JSON 对象

`create_*` 接口仍然以显式 JSON object 交互，但不直接把 Dioxus server function 写成“单个 struct 参数”。原因是 Dioxus 在这种写法下会要求 REST body 变成 `{"input": {...}}`，这不符合当前项目希望暴露的普通 JSON 对象形态。

因此实现上保留扁平字段签名，但请求体字段集必须与 `CreateAcgConfigRequestDto` / `CreateDdpResourceRequestDto` 一致。这样既保留了直觉化的 REST body，也保证了 server function 与 REST 共享同一份字段语义。

## Risks / Trade-offs

- [旧路由与旧 API 会失效] → 当前项目仍处于快速演进期，同步更新文档与 smoke 脚本，不保留兼容层
- [跨层重命名范围较大] → 统一改 `core/api/ui/docs/scripts`，并在最后做全仓搜索与 smoke 回归
- [Dioxus server function DTO 调整可能引入调用方式回归] → 直接让 UI 也走 DTO 调用，并用 `cargo check` + smoke 验证

## Migration Plan

1. 新增本 change 的 proposal / design / specs / tasks
2. 重命名 core、api、ui 中的服务标识与 DTO
3. 更新 OpenSpec 旧 change、README 与 smoke 脚本
4. 运行 `cargo check` 与 smoke 脚本确认新路径可用

## Open Questions

- 暂无。本次按不保留旧命名兼容层推进。
