## 1. OpenSpec Alignment

- [x] 1.1 编写本次 `align-service-identities-acg-ddp` 的 proposal、design 与 specs
- [x] 1.2 定义 `service-identity-contract` 对 `acg/ddp`、路由与 HTTP contract 的要求

## 2. Contract And Runtime Rename

- [x] 2.1 将 `core` 中的 gateway/deception 实体、状态字段与用例命名统一为 acg/ddp
- [x] 2.2 将 `api` 中的 DTO、server function 与 REST 路径统一为 acg/ddp，并让创建接口使用 DTO JSON 输入

## 3. UI Surface Rename

- [x] 3.1 将 `ui` feature 目录、页面导出、服务目录与 Dioxus 路由统一为 acg/ddp
- [x] 3.2 更新控制台首页与服务页中的服务摘要逻辑，消除旧标识判断

## 4. Docs And Verification

- [x] 4.1 更新 README、smoke 脚本与相关 OpenSpec 文档中的旧命名残留
- [x] 4.2 运行 `cargo check` 与 smoke 验证，确认新路径和交互链路可用
