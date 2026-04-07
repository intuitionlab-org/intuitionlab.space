## 1. OpenSpec Alignment

- [x] 1.1 编写 `acg-query-concurrency-hardening` 的 proposal、design、specs 与 tasks
- [x] 1.2 定义 `acg-config-query-view` 对组装读模型与 adapter 复用的要求

## 2. Core

- [x] 2.1 在 `core` 中增加 ACG 配置读模型与查询函数
- [x] 2.2 重构 ACG 状态流转实现，避免嵌套式跨 store 读取

## 3. API

- [x] 3.1 让 `api` 通过 `core` 的 ACG 配置读模型构建 DTO

## 4. Verification

- [x] 4.1 运行 `cargo fmt` 与 `cargo check`
- [x] 4.2 运行 smoke，确认 ACG 链路未回退
