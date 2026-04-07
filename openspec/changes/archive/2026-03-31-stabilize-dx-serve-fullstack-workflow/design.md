## Context

目前 `dx serve` 的真实失败模式已经定位清楚：

- `dx` 成功完成 server build
- server 子进程随后以 `exit status: 101` 退出
- 手动运行 `target/dx/.../intuitionlab-ui` 可复现 panic
- panic 原因是 `/assets` 路由被重复注册

根因不是 Dioxus CLI 坏了，而是我们在 `serve_dioxus_application` 之外，又手动用 `ServeDir` 挂了一次 `/assets`。在普通直接运行时，这个问题被手工静态目录掩盖；在 `dx serve` 生成的 `public/assets` 环境里，就会和 Dioxus 自带资产路由直接冲突。

## Goals / Non-Goals

**Goals:**

- 让 `dx serve --package intuitionlab-ui` 成为可用的主开发链路
- 让静态样式资源走 Dioxus 官方资产入口，而不是继续手动补 ServeDir
- 增加一条专门验证 `dx serve` 的工程检查

**Non-Goals:**

- 不重写现有 UI 架构
- 不改动业务 API
- 不引入新的前端构建系统

## Decisions

### 1. 移除手动 `/assets` ServeDir

`serve_dioxus_application` 本身会处理 Dioxus 资产与 `public` 目录，因此不再手动挂 `/assets`。这能直接消除当前的路由冲突。

### 2. 样式入口改用 Dioxus 官方 asset 宏

页面不再直接写死 `href: "/assets/site.css"`，而是通过 `asset!("/assets/site.css")` 声明静态资源入口。这样 Dioxus 在 dev 和 build 场景下都能把这份样式纳入自己的资产系统。

### 3. 增加单独的 `dx serve` 检查脚本

现有 smoke 更偏运行时业务链路，不适合承担慢启动的 dev workflow 检查。因此单独加一个轻量脚本，用更长等待窗口去验证 `dx serve` 代理、首页和 CSS 入口。

## Risks / Trade-offs

- [去掉 ServeDir 后直接运行可能再次丢静态资源] → 用 asset 宏接入并做直接运行、dx serve 双验证
- [新增脚本拉长本地验证时间] → 不纳入每次 smoke，只作为开发链专项检查
- [README 变复杂] → 只保留清晰的主路径和补充说明

## Migration Plan

1. 编写 change 工件
2. 改用 asset 宏接入样式
3. 移除手动 `/assets` ServeDir
4. 新增 `dx serve` 检查脚本
5. 更新 README 并实际验证

## Open Questions

- 暂无。本轮以恢复 `dx serve` 可用性为唯一目标。
