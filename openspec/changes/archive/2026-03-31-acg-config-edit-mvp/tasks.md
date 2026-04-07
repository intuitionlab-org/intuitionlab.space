## 1. OpenSpec Alignment

- [x] 1.1 编写 `acg-config-edit-mvp` 的 proposal、design、specs 与 tasks
- [x] 1.2 定义 `acg-config-editing` 对原位更新、稳定身份与编辑模式的要求

## 2. Core And API

- [x] 2.1 在 `core` 中增加 ACG 配置更新用例，并复用现有校验规则
- [x] 2.2 在 `api` 中暴露 ACG 配置更新合约

## 3. UI

- [x] 3.1 让 ACG 表单支持 create / edit 双模式
- [x] 3.2 在配置卡片中提供编辑入口，并支持保存后刷新列表

## 4. Verification

- [x] 4.1 运行 `cargo fmt` 与 `cargo check`
- [x] 4.2 运行 smoke，确认创建、编辑与既有主链路未回退
