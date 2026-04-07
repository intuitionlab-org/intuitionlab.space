## 1. OpenSpec Alignment

- [x] 1.1 编写 `acg-certificate-binding-mvp` 的 proposal、design、specs 与 tasks
- [x] 1.2 定义 `acg-certificate-binding` 对证书引用和 Ready 校验的要求

## 2. Core And API

- [x] 2.1 在 `core` 中增加 `certificate_ref` 和最小校验
- [x] 2.2 在 `api` 中同步证书引用字段

## 3. UI

- [x] 3.1 在 ACG 表单与模板中加入证书引用
- [x] 3.2 在配置卡片中展示证书引用

## 4. Verification

- [x] 4.1 运行 `cargo fmt` 与 `cargo check`
- [x] 4.2 运行 smoke，确认主链路未回退
