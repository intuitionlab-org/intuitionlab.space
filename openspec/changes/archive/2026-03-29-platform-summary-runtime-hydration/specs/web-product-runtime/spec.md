## MODIFIED Requirements

### Requirement: Web consumes system capability through HTTP API
正式 Web 前端 SHALL 通过显式 HTTP client 使用共享 `api` contract，而不是直接调用 Rust 函数或 server function；在静态导出场景下，它仍必须在运行期回到 live API 获取当前 summary 状态。

#### Scenario: Web calls API over HTTP
- **WHEN** Web 页面请求系统能力
- **THEN** 调用必须通过正式 HTTP API 完成，并支持显式的 base URL 配置

#### Scenario: Static export recovers live summary at runtime
- **WHEN** 正式 Web 前端以静态导出形式运行
- **THEN** summary、banner 和 pulse 相关视图必须在 hydration 后通过正式 HTTP API 恢复当前运行期状态
