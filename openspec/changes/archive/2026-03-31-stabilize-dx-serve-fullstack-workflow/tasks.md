## 1. OpenSpec Alignment

- [x] 1.1 编写 `stabilize-dx-serve-fullstack-workflow` 的 proposal、design、specs 与 tasks
- [x] 1.2 定义 `dx-serve-workflow` 对资产入口和路由冲突修复的要求

## 2. Runtime Fix

- [x] 2.1 改用 Dioxus 官方资产入口声明主样式
- [x] 2.2 移除与 Dioxus 内建资产处理冲突的手动 `/assets` ServeDir

## 3. Developer Workflow

- [x] 3.1 增加专门验证 `dx serve` 的脚本
- [x] 3.2 更新 README，使推荐开发方式与真实可用链路一致

## 4. Verification

- [x] 4.1 运行 `cargo fmt` 与 `cargo check`
- [x] 4.2 实测 `dx serve --package intuitionlab-ui` 可访问首页与主样式
