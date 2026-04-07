## 1. OpenSpec Alignment

- [x] 1.1 编写 `acg-upstream-target-mvp` 的 proposal、design、specs 与 tasks
- [x] 1.2 定义 `acg-upstream-targeting` 对上游对象、引用关系与控制台管理的要求

## 2. Core And API

- [x] 2.1 在 `core` 中增加 ACG upstream target 对象与 CRUD 规则
- [x] 2.2 让 ACG 配置改为引用 upstream target，并在 `api` 中暴露富化后的配置合约

## 3. UI

- [x] 3.1 为 ACG 控制台增加 upstream target 管理页和导航入口
- [x] 3.2 改造 ACG 配置页、卡片与总览页，使其基于 upstream target 工作

## 4. Verification

- [x] 4.1 运行 `cargo fmt` 与 `cargo check`
- [x] 4.2 运行 smoke，确认 upstream 与配置链路未回退
