## 1. OpenSpec Alignment

- [x] 1.1 编写 `ddp-incident-queue-mvp` 的 proposal、design、specs 与 tasks
- [x] 1.2 定义 `ddp-incident-queue` 对处置对象、状态和事件关联的要求

## 2. Core And API

- [x] 2.1 在 `core` 中增加 DDP incident 对象与最小校验
- [x] 2.2 在 `api` 中暴露 DDP incident 的创建、列表和删除能力

## 3. UI

- [x] 3.1 为 DDP 控制台增加处置队列页
- [x] 3.2 让 DDP 总览页反映最小处置摘要

## 4. Verification

- [x] 4.1 运行 `cargo fmt` 与 `cargo check`
- [x] 4.2 运行 smoke，确认主链路未回退
