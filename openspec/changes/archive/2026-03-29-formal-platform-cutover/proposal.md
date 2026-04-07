## Why

当前仓库虽然已经声明了长期主线是 `core + api + axum + web(next.js + shadcn) + desktop(tauri packaging) + ffi`，但实际运行时仍然停留在 `Dioxus fullstack` 单体形态：`api` 仍绑定 server function 语义，`ui` 仍兼任 HTTP 启动器，`ffi` 仍通过 `ui` 暴露服务能力。继续在这个基础上叠加 Next.js 或 Tauri，只会把旧运行时再包一层壳，而不会真正完成架构切换。

现在需要把长期主线变成正式实现主线，完成共享 contract、HTTP carrier、Web 交付面、桌面壳和宿主边界的实际切分。

## What Changes

- **BREAKING** 将 `api` 从 Dioxus server function 语义中拆出，收敛为共享 DTO、错误 envelope 与 route contract
- **BREAKING** 引入独立的 `axum` HTTP carrier 作为正式服务运行时，不再由 `ui` 负责 API 服务启动
- 引入正式 `web/` 目录，以 `Next.js + shadcn` 承载官网与轻量控制台
- 引入正式 `desktop/` 目录，以 `Tauri` 作为 `web` 的桌面打包壳层
- **BREAKING** 让 `ffi` 通过正式 `axum` carrier 暴露服务能力，并移除 `ffi -> ui` 依赖
- 将当前 Dioxus UI 降级为过渡参考资产，不再作为正式主线的运行入口、开发入口与验证入口

## Capabilities

### New Capabilities
- `axum-api-runtime`: 定义共享 `api` contract 的正式 `axum` 承载、JSON 交互和独立服务启动方式
- `web-product-runtime`: 定义正式 `web` 交付面的 Next.js 目录、API 消费方式与基础运行入口
- `desktop-shell-runtime`: 定义 `desktop` 作为 `web` 的 Tauri 打包壳层及其开发入口

### Modified Capabilities
- `ffi-host-boundary`: 调整 FFI 的服务暴露能力，使其基于正式 `axum` carrier，而不是通过 UI 运行时转接
- `dx-serve-workflow`: 取消 Dioxus `dx serve` 作为正式第一方开发与交付要求

## Impact

- Rust workspace：`crates/api`、`crates/ffi`、新建 `axum` carrier crate、workspace 依赖组织
- Web runtime：新增 `web/` Next.js 工程、Node workspace、HTTP client 与页面骨架
- Desktop runtime：新增 `desktop/` Tauri 打包壳层与前端复用配置
- 文档与脚本：`README.md`、`ARCHITECTURE.md` 对应落地说明、开发脚本与 smoke 检查链路
- 过渡资产：当前 `crates/ui` 的主线定位、运行脚本与验证方式
