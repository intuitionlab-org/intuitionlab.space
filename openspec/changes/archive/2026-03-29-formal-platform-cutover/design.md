## Context

当前仓库的长期架构已经明确，但正式实现仍停留在 `Dioxus fullstack` 单体运行时：

- `api` 通过 Dioxus server function 宏同时承担 contract 与 transport
- `ui` 同时承担页面渲染、SSR 路由、静态资源托管与 HTTP 服务启动
- `ffi` 通过 `ui` 构建服务路由，形成 `ffi -> ui` 依赖

这导致三个问题：

1. `api` 不是共享 contract，而是框架绑定的 transport 代码
2. `ffi` 不是独立宿主边界，而是通过 UI 运行时间接暴露服务
3. `web` 与 `desktop` 无法在正确边界上落地，只能继续包裹旧运行时

此外，正式技术选型已经固定为：

- HTTP carrier: `axum`
- Web runtime: `Next.js + shadcn`
- Desktop shell: `Tauri`

因此本次切换必须围绕“边界重建”推进，而不是先重写页面。

## Goals / Non-Goals

**Goals:**

- 将 `api` 收敛为纯共享 contract，不再依赖 Dioxus server function 语义
- 引入独立 `axum` carrier，作为正式 HTTP 服务入口
- 引入正式 `web/` Next.js runtime，并通过 HTTP 使用共享 `api`
- 引入正式 `desktop/` Tauri 打包壳层，并承载正式 Web 前端代码
- 让 `ffi` 直接依赖 `core` 与正式 `axum` carrier，不再依赖 `ui`
- 停止把 Dioxus 运行时作为正式开发入口、正式交付入口与正式验证入口

**Non-Goals:**

- 不在本 change 中扩展新的业务领域能力
- 不在本 change 中解决鉴权、多租户、账户体系等尚未定案的横切需求
- 不在本 change 中追求对 Dioxus 页面逐像素复刻；优先保证边界正确和主链可运行

## Decisions

### 1. 仓库收敛为 `core + api + http(axum) + web + desktop + ffi`

正式目录结构收敛为：

```text
crates/
  core/      # system body
  api/       # shared service contract
  http/      # formal axum carrier
  ffi/       # host adapter boundary

web/         # Next.js + shadcn
desktop/     # Tauri shell (src-tauri)
```

`crates/ui` 不再作为正式主线的一部分。它可以在短期内保留为迁移参考，但必须退出正式 workspace 入口与正式脚本入口。

之所以引入 `crates/http` 而不是继续让 `api` 持有 `axum` 代码，是为了保持“contract”和“carrier”是两个不同层次。`axum` 是正式技术实现，不等于 `api` 本身。

备选方案：

- 继续在 `api` 中直接写 `axum` handler：会再次把 contract 和 transport 混在一起
- 继续把 server runtime 放在 `ui`：会保留当前最主要的结构错误

### 2. `api` 只保留 DTO、envelope、route contract 和输入模型

`crates/api` 将负责：

- DTO
- request / response body types
- 错误 envelope
- route path 常量或模块化 route 语义

`crates/api` 不再负责：

- `axum` handler
- `ServerFnError`
- Dioxus 宏
- 通过 exploded arguments 模拟 JSON body

当前仓库里已经存在一部分 DTO 类型，本次切换会继续收敛写接口输入，让正式 API 直接消费 JSON object DTO，而不是 server function 风格的散参数。

备选方案：

- 保留 Dioxus 约束并让 Next.js 通过特殊 body 形状兼容：会让正式 REST contract 被过渡框架反向塑形

### 3. `crates/http` 成为唯一正式 HTTP 服务入口

`crates/http` 将承载：

- `AppBackend` / `AppState` 到 HTTP router 的映射
- `axum` handler、extractor 和 response mapping
- 中间件、trace、健康检查与服务启动

适配层消费方式统一为：

- `web` 通过 HTTP 使用 `crates/http`
- `desktop` 通过其承载的 `web` 前端间接使用 `crates/http`
- `ffi` 若要暴露服务能力，也通过 `crates/http` 启动嵌入式服务

这样做的理由是：

- 所有外部交付面面向同一套正式服务载体
- `ffi` 不再通过 `ui` 转接服务能力
- HTTP 行为可以独立测试，而不是夹在 UI SSR 里

### 4. `core` 与 HTTP 载体配置分离

当前 `ServeConfig` 把 `host` / `port` 也放进了 `core`，这会把 transport 关注点泄漏到系统本体中。

本次切换将：

- 让 `core` 只保留 backend boot 所需配置
- 让 `crates/http` 持有 HTTP 监听配置

`AppBackend` 仍然保持为适配层的主要 Rust 入口，不让新交付面绕过它直接绑定领域用例。

备选方案：

- 继续让 `core` 持有 `host` / `port`：短期省事，但会让嵌入式/本地调用场景继续携带不必要的 HTTP 假设

### 5. `web/` 使用 Next.js App Router，通过显式 HTTP client 消费 `api`

`web/` 将使用：

- `Next.js`
- `TypeScript`
- `shadcn`
- App Router

前端不再直接调用 Rust 函数，也不再依赖 server function 魔法，而是通过显式 HTTP client 调用正式 API。

这样做的收益：

- Web 和 Desktop 能共享同一套前端代码与 UI 组件
- 错误处理、base URL、缓存和认证边界都可显式控制
- Web 首屏策略由 Next.js 决定，而不是被 Rust UI 框架绑定

### 6. `desktop/` 使用 Tauri 打包正式 `web`，而不是形成另一套前端边界

`desktop/` 的目标是把正式 `web` 前端打包到桌面，而不是形成另一套并列产品前端，也不是把 Web 的服务端运行时直接嵌进桌面壳。

因此本次切换采用：

- 开发时：Tauri 指向 `web` 的 dev server
- 打包时：Tauri 指向 `web` 产出的静态前端构建

这意味着：

- `desktop` 复用的是 `web` 前端代码、组件和 HTTP client
- `desktop` 不定义独立业务边界
- `desktop` 不依赖 Next.js 的服务端运行时

这是当前 Tauri 正式支持路径下更稳妥的做法，也与“desktop 只是 web 的桌面打包层”一致。

### 7. 迁移顺序按“先切边界，再迁移页面”执行

实施顺序固定为：

1. 拆 `api` 的 Dioxus 语义
2. 引入正式 `axum` carrier
3. 让 `ffi` 改为依赖 `http` 而不是 `ui`
4. 建立 `web/` Next.js 骨架并接入 API
5. 建立 `desktop/` Tauri 壳层并复用 `web`
6. 收敛脚本、文档、workspace 与过渡资产定位

这样做是为了避免把页面迁移建立在错误边界上，导致需要二次返工。

## Risks / Trade-offs

- [Next.js Web 的 SSR 能力与 Tauri 打包模型不完全对称] → `desktop` 复用同一套 React 前端代码和 API client，但不复用 Web 服务端运行时；桌面打包目标保持静态前端兼容
- [迁移期会短暂存在新旧两套前端资产] → 先移除正式入口和依赖关系，再逐步清理 Dioxus 资产，避免一次性大删除导致回归无法定位
- [API 输入模型从散参数切为 JSON DTO 会引发调用侧破坏性变更] → 先统一 DTO 和错误 envelope，再迁移前端调用与 FFI 暴露
- [FFI 服务暴露路径切换会影响宿主启动时序] → 保持 backend handle 作为主概念，服务暴露只是可选附加能力
- [工具链从纯 Rust 扩展到 Rust + Node] → 在仓库根部提供统一脚本入口，并明确正式开发入口不再是 `dx serve`

## Migration Plan

1. 建立 `formal-platform-cutover` 规格与任务，锁定新主线的正式产物
2. 引入 `crates/http`，并把 `api` 收敛为纯 contract
3. 迁移 `ffi` 的服务暴露能力到 `crates/http`
4. 建立 `web/` Next.js 工程和基础 API client，迁移首页、服务入口和轻量控制台入口
5. 建立 `desktop/` Tauri 壳层，接入 `web` 的 dev/build 产物
6. 更新脚本、README、workspace 和验证方式，移除 Dioxus 作为正式入口

回滚策略：

- 在迁移中保留 Dioxus 代码作为临时参考
- 但一旦正式入口、脚本和 workspace 已切换，不再把 Dioxus 当成主链回滚目标
- 若新链路阻塞，应在 `http` / `web` / `desktop` 内修复，而不是重新把正式入口切回旧运行时

## Open Questions

- 当前阶段不保留开放性选型问题。长期栈、边界和目录方向已经确定，本 change 的重点是执行切换。
