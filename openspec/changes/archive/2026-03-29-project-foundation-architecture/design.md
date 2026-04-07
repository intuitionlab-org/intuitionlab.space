# Design: project-foundation-architecture

## 1. 长期主线声明

本项目的长期正式主线采用以下结构：

```text
desktop(tauri packaging) -> web(nextjs + shadcn) -> api -> axum -> core

ffi --------------------> core
ffi --------------------> api/axum (service exposure when needed)
```

这条主线是后续实现、规范与交付决策的长期基线。

## 2. 主线层次与职责

### core

`core` 是系统能力本体，负责：

- 领域模型
- 用例
- 查询视图
- 状态流转与规则
- 基础运行时状态

`core` 不负责：

- HTTP
- UI
- 宿主 ABI

### api

`api` 是共享服务 contract，负责：

- DTO
- request/response 语义
- 错误 envelope
- route 语义
- 面向多种消费者的稳定 JSON/HTTP 约定

`api` 不负责：

- 领域规则本体
- UI 组件
- 宿主生命周期管理

### axum

`axum` 是 `api` 的正式 HTTP 承载层，负责：

- router
- middleware
- extractor/response mapping
- 服务启动与 HTTP transport

这里强调：

- `api` 是 contract
- `axum` 是该 contract 的正式 HTTP 承载实现

`api` 不等于 `axum`，但长期正式实现默认由 `axum` 承载。

### web

`web` 是正式产品前端，采用：

- `Next.js`
- `shadcn`

负责：

- 正式页面
- 正式控制台
- SSR/streaming
- 正式组件体系

`web` 通过 `api` 使用系统能力，而不是直接依赖 `core`。

### desktop

`desktop` 是以 `Tauri` 为正式壳层的 Web 桌面打包层，负责：

- 桌面容器与打包
- 窗口与桌面生命周期
- 承载正式 `web` 前端

这里明确：

- `desktop` 的正式技术载体是 `Tauri`
- `Tauri` 负责围绕 `web` 的桌面容器、窗口、生命周期与本地桥接
- `desktop` 不构成另一套并列产品前端

### ffi

`ffi` 是宿主适配边界，不是另一套后端，也不是简单“入口”。

它面向宿主暴露两类能力：

1. 基于 `api/axum` 的服务暴露能力
   - 启动服务
   - 让宿主访问统一共享接口

2. 基于 `core` 的本地调用能力
   - 执行不值得 HTTP 化的本地操作
   - 暴露宿主特有的生命周期/控制能力

因此：

- `ffi` 可以复用 `api` 的服务能力
- 也可以直接适配 `core` 的本地能力
- 但它本身不应演化为另一套业务核心

## 3. 依赖与消费关系

### 正式依赖方向

```text
web ------> api ------> core
desktop --> web ------> api ------> core
ffi ------> core
ffi ------> api/axum (when service exposure is needed)
```

### 不推荐的方向

```text
web ------> core
desktop --> core
ffi ------> web
```

原因：

- 正式前端直连 `core` 会破坏共享 contract
- `ffi` 依赖 `web` 会把宿主边界错误地绑定到前端工程

## 4. 对过渡实现的态度

当前仓库中仍可能存在一些过渡资产或探索实现。它们的存在不改变长期主线。

特别是：

- 探索性 UI
- 过渡性组件组织
- 早期 fullstack 承载方式

这些都不应再被当成长期正式主线的一部分。

## 5. 设计判断规则

后续凡遇到新能力，优先按以下规则判断其归属：

1. 若它属于领域能力，进入 `core`
2. 若它属于可被多前端/多交付面共享的服务 contract，进入 `api`
3. 若它属于 `api` 的正式 HTTP 承载，进入 `axum`
4. 若它属于正式用户体验，进入 `web`
5. 若它属于围绕 `web` 的 Tauri 打包、窗口管理与桌面生命周期，进入 `desktop`
6. 若它属于宿主适配、嵌入、生命周期或本地能力暴露，进入 `ffi`

## 6. 当前阶段最重要的设计约束

当前最重要的不是继续优化局部实现，而是保证：

- 主线叙事稳定
- 局部规范服从主线
- `api` 逐步成长为真正的共享服务边界
- `ffi` 保持宿主适配边界，而不是吞掉共享 contract 的职责
