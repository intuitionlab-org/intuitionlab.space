## MODIFIED Requirements

### Requirement: Formal web runtime lives in Next.js
系统 SHALL 以 `web/` 目录中的 `Next.js` 工程作为唯一正式产品前端；桌面形态只是该前端的 Tauri 打包结果。

#### Scenario: Web entry is provided by Next.js app
- **WHEN** 开发者启动正式 Web 前端
- **THEN** 前端必须由 `web/` 中的 Next.js runtime 提供，而不是由 Rust UI runtime 提供

#### Scenario: Desktop packages the same formal web runtime
- **WHEN** 开发者查看桌面形态
- **THEN** 它必须被理解为 `web/` 正式前端的桌面打包结果，而不是第二套并列前端
