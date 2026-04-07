## Why

当前 `core/src/service.rs` 同时承载了运行时初始化、数据 seed、ETL 触发、分析库打开和领域用例，这会让“系统启动逻辑”和“业务用例”越绑越紧。继续在这个文件上叠功能，会把 runtime 演进和领域演进都拖慢。

## What Changes

- 将 `bootstrap_app_state` 及相关 seed / analytics 初始化逻辑从 `service.rs` 抽到独立 runtime 模块
- 保持 `AppBackend::boot`、`api`、`ui`、`ffi` 的外部行为不变
- 让 `service.rs` 更接近纯领域用例集合

## Capabilities

### New Capabilities

- `core-runtime-bootstrap`: 定义 core 运行时初始化与领域用例的分离边界

### Modified Capabilities

None.

## Impact

- `crates/core/src/lib.rs`
- `crates/core/src/backend.rs`
- `crates/core/src/service.rs`
- `crates/core/src/runtime.rs`
- `openspec/changes/core-runtime-split/*`
