## 1. OpenSpec Alignment

- [x] 1.1 编写 `ui-feature-state-hardening` 的 proposal、design、specs 与 tasks
- [x] 1.2 定义 `service-system-feature-state` 对 feature 级共享状态与页面动作边界的要求

## 2. Routing And State

- [x] 2.1 为 ACG 与 DDP system 建立嵌套路由 layout 作用域
- [x] 2.2 在 `state.rs` 中引入 feature store 与最小列表动作

## 3. UI Integration

- [x] 3.1 改造 ACG system 页面消费共享 store
- [x] 3.2 改造 DDP system 页面消费共享 store

## 4. Verification

- [x] 4.1 运行 `cargo fmt` 与 `cargo check`
- [x] 4.2 运行 smoke，确认 system 主链路未回退
