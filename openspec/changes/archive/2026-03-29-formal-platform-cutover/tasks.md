## 1. Shared Backend Boundary Cutover

- [x] 1.1 将 `crates/api` 收敛为纯共享 contract，移除 Dioxus server function 宏、框架错误类型与散参数写接口
- [x] 1.2 新建正式 `axum` carrier crate，提供独立 router、handler、JSON body 提取与服务启动入口
- [x] 1.3 将 backend boot 配置与 HTTP 监听配置分离，避免 `core` 继续持有 transport 关注点

## 2. Adapter Migration

- [x] 2.1 迁移 `ffi` 的服务暴露能力到正式 `axum` carrier，并移除 `ffi -> ui` 依赖
- [x] 2.2 调整 Rust workspace 与正式运行入口，使 Dioxus UI 退出主线构建与主线运行路径
- [x] 2.3 重写开发与 smoke 脚本，改为面向 `api` / `web` / `desktop` 的正式入口

## 3. Formal Web Runtime

- [x] 3.1 建立 `web/` Next.js 工程、Node workspace 与正式前端脚本入口
- [x] 3.2 在 `web/` 中实现共享 HTTP client、API base URL 配置和核心产品入口页面
- [x] 3.3 建立 `shadcn` 基础 UI 壳层，并承接官网、服务入口与轻量控制台入口

## 4. Formal Desktop Shell

- [x] 4.1 建立 `desktop/` Tauri 壳层，并接通 `web` 的开发与构建产物
- [x] 4.2 明确桌面端通过共享 API 工作的开发入口与运行约束

## 5. Verification And Documentation

- [x] 5.1 更新 `README.md`、OpenSpec 入口和相关说明，使正式主线与实际运行方式一致
- [x] 5.2 运行 Rust / Node 侧检查与关键 smoke 流程，确认新主线可启动并通过基本回归

当前剩余阻塞主要是环境层而非结构层：

- 本容器缺少 Tauri Linux system dependencies
- `surrealdb-core` 冷编译在低内存环境下仍然较慢

已完成的验证证据：

- `npm run test:http`
- `npm run check:platform`
- `npm run smoke:api:lowmem`
- `npm run build:web:desktop`
