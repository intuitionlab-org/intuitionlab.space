## 1. OpenSpec Alignment

- [x] 1.1 编写 `core-runtime-split` 的 proposal、design、specs 与 tasks
- [x] 1.2 定义 `core-runtime-bootstrap` 对 runtime / domain 分离边界的要求

## 2. Core Refactor

- [x] 2.1 新增 `core::runtime` 模块并迁移 `bootstrap_app_state`
- [x] 2.2 将 seed 与 analytics 初始化辅助逻辑从 `service.rs` 移出

## 3. Integration Update

- [x] 3.1 更新 `lib.rs` 与 `backend.rs` 的引用，保持对外导出不变
- [x] 3.2 确认 `api`、`ui`、`ffi` 不需要调用面改动

## 4. Verification

- [x] 4.1 运行 `cargo check`
- [x] 4.2 运行 smoke 脚本，确认主链路未回退
