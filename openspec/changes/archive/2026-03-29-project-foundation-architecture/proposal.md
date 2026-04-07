# Proposal: project-foundation-architecture

## Summary

为项目建立长期不变的主线架构声明，明确 `core`、`api`、`axum`、`web`、`desktop(Tauri packaging)`、`ffi` 的职责与关系，避免后续继续在“正式前端在哪里、HTTP 由谁承载、Tauri 到底是打包层还是第二前端、FFI 到底算什么”这些问题上摇摆。

## Problem

当前仓库已经完成了大量结构清理，但全局架构语言仍然停留在较早期的叙事中：

- `core / api / ui / ffi`
- Dioxus 既是探索面，也一度承担正式前台想象
- `ffi` 被描述成“入口”，但其真实角色更接近宿主适配边界

而经过最近几轮 review，我们已经达成更稳定的长期判断：

- `core` 是系统能力本体
- `api` 是共享服务 contract
- `axum` 是 `api` 的正式 HTTP 承载层
- `web` 采用 `Next.js + shadcn` 作为正式产品前端
- `desktop` 以 `Tauri` 作为 `web` 的桌面打包层，而不是另一套并列产品前端
- `ffi` 作为宿主适配边界，既可暴露服务能力，也可直接适配部分本地能力

如果不把这套长期主线正式记录下来，后续实现仍会默认围绕旧叙事推进。

## Goals

- 记录长期主线：`core + api + axum + web(nextjs + shadcn)`
- 记录 `desktop(Tauri)` 作为 `web` 桌面打包层的角色
- 记录 `ffi` 作为宿主适配边界的双重能力来源
- 明确哪些属于主线架构，哪些只是过渡或阶段性实现
- 为后续所有实现与规范提供统一判断基线

## Non-goals

- 不在本 change 中完成 `web/` 或 `desktop/` 的代码引入
- 不在本 change 中完成目录迁移
- 不在本 change 中实现 `api` 的错误 envelope、分页或鉴权
- 不在本 change 中清理全部过渡资产

## Capabilities

### New Capabilities

- `platform-delivery-architecture`: 定义系统长期主线、交付形态与宿主边界

### Modified Capabilities

None.

## Proposed Direction

长期主线采用：

```text
core -> api -> axum -> web(nextjs + shadcn)
desktop(tauri packaging) -> web(nextjs + shadcn) -> api

ffi ----> core
ffi ----> api/axum (service exposure when needed)
```

其中：

- `core`：领域核心
- `api`：共享服务 contract
- `axum`：正式 HTTP 承载层
- `web`：正式产品前端
- `desktop`：以 Tauri 承载的 Web 桌面打包层
- `ffi`：宿主适配边界

## Expected Outcome

- 形成一份长期稳定的系统主线声明
- 后续局部设计不再继续凌驾于主线之上
- 团队对 `ffi`、`api`、`web`、`desktop` 的关系有统一语言
