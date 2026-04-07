## Context

当前 `core` 的边界理念本身没问题，但 `service.rs` 已经承担过多责任：

- 初始化数据目录
- 创建 SurrealDB
- 写入 seed 数据
- 打开 DuckDB 写连接
- 触发 ETL
- 打开 DuckDB 只读连接
- 构造 `AppState`
- 承担 insights / acg / ddp 用例

这会导致 runtime 调整和用例调整共用一个文件，后续很难独立演进。

## Goals / Non-Goals

**Goals:**

- 让 runtime/bootstrap 责任从领域用例模块中分离
- 保持外部调用面不变
- 为后续更细粒度的 runtime / infra 拆分铺路

**Non-Goals:**

- 不重做 `core` 全部模块结构
- 不改动 `AppBackend` 的对外方法签名
- 不改变现有 ACG / DDP / insights 行为

## Decisions

### 1. 新增 `core::runtime` 模块

创建专门的 `runtime.rs` 承载：

- `bootstrap_app_state`
- seed 初始化辅助函数
- analytics 初始化辅助函数

这样 `service.rs` 可以只保留与业务对象直接相关的用例。

### 2. 维持 `bootstrap_app_state` 的导出位置

虽然实现迁移到 `runtime.rs`，但 `lib.rs` 仍继续导出 `bootstrap_app_state`，避免 `backend`、`ui`、`ffi` 层发生无意义接口震荡。

### 3. 保持 ETL 与 DB 模块职责不变

本轮不把 `db` 或 `etl` 再细拆，只把它们从 `service.rs` 的启动编排中解耦出来。进一步的 infra 分层可以留给后续 change。

## Risks / Trade-offs

- [改动后引入启动回归] → 保持导出和调用面不变，只移动实现与私有辅助函数
- [拆得不够彻底] → 本轮目标是先把最明显的 runtime / domain 混合解除，而不是一次性做全量模块化
- [继续存在单一大 usecase 文件] → 属于下一阶段问题，本轮先控制最关键的 runtime 耦合

## Migration Plan

1. 编写 change 工件
2. 新增 `runtime.rs` 并迁移 bootstrap 实现
3. 更新 `lib.rs` / `backend.rs` 的导入引用
4. 运行 `cargo check` 和 smoke 回归

## Open Questions

- 暂无。本轮先做最小但有效的结构切分。
