## 1. OpenSpec Alignment

- [x] 1.1 编写 `core-service-module-splitting` 的 proposal、design、specs 与 tasks
- [x] 1.2 定义 `core-service-domain-boundaries` 对领域切片与稳定导出面的要求

## 2. Core Refactor

- [x] 2.1 将 insight 相关 use case 拆到独立模块
- [x] 2.2 将 ACG 相关 use case、helper 与测试拆到独立模块
- [x] 2.3 将 DDP 相关 use case 拆到独立模块，并保留最小共享 util

## 3. Verification

- [x] 3.1 运行 `cargo fmt` 与 `cargo check`
- [x] 3.2 运行 smoke，确认 core 对外行为未回退
