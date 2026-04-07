## 1. OpenSpec Alignment

- [x] 1.1 编写 `css-layered-style-architecture` 的 proposal、design、specs 与 tasks
- [x] 1.2 定义 `css-layered-style-system` 对入口清单、分层目录和 utility 收敛的要求

## 2. Asset Restructure

- [x] 2.1 将 `site.css` 重构为入口清单
- [x] 2.2 建立 `foundation / layout / components / features` 分层样式目录

## 3. Style Integrity

- [x] 3.1 将现有样式迁移到对应职责文件
- [x] 3.2 补齐高频缺失 utility，避免模板类名假生效

## 4. Verification

- [x] 4.1 运行 `cargo fmt` 与 `cargo check`
- [x] 4.2 运行 smoke 脚本，确认样式入口与页面主链路正常
