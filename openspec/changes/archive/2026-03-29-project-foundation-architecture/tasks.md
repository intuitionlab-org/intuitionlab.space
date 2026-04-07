## 1. Architecture Statement

- [x] 1.1 将长期主线收敛为 `core + api + axum + web(nextjs + shadcn)`
- [x] 1.2 明确 `desktop(Tauri)` 作为 `web` 的桌面打包层
- [x] 1.3 明确 `ffi` 作为宿主适配边界，而不是另一套后端

## 2. Boundary Language

- [x] 2.1 说明 `api` 是共享服务 contract，`axum` 是正式 HTTP 承载层
- [x] 2.2 说明 `web` 通过 `api` 工作，而 `desktop` 通过承载 `web` 继承该边界
- [x] 2.3 说明 `ffi` 既可暴露服务能力，也可直接适配 `core` 本地能力

## 3. Follow-up Work

- [x] 3.1 后续以 `api` 正式化为中心，继续推进错误 envelope、分页/筛选与聚合接口
- [x] 3.2 后续引入 `web/` 与 `desktop/` 的正式目录实现
- [x] 3.3 后续重新评估现有过渡层在长期主线中的位置

当前 follow-up 状态：

- `api` 错误 envelope 已正式落地到 `crates/api`、`crates/http` 和 `web/lib/api.ts`
- 分页、筛选与 collection aggregate summary contract 已进入 `api-query-contract-foundation` 并完成 API / HTTP / smoke 主链落地
- `web/` 与 `desktop/` 已成为正式目录实现
- 过渡 Dioxus 资产已退入 `legacy/`，`dx-serve-workflow` 主规格已按正式主线重写
- 剩余未完成的是 `api-query-contract-foundation` 中的 UI query-state 页面收敛，而不是平台架构主线本身
