## MODIFIED Requirements

### Requirement: Web and desktop are formal delivery surfaces
`web` SHALL 被视为正式产品前端；`desktop` SHALL 被视为该正式前端的桌面打包/容器层，而不是另一套并列业务前端。

#### Scenario: Formal web uses shared contract
- **WHEN** 正式 Web 前端请求系统能力
- **THEN** 它必须通过共享 `api` contract 访问后端

#### Scenario: Desktop packages the formal web frontend
- **WHEN** 开发者描述 `desktop` 的长期角色
- **THEN** 它必须被理解为 `web` 的 Tauri 打包/容器层，而不是一个独立的正式产品前端

### Requirement: Desktop is carried by Tauri
`desktop` SHALL 以 `Tauri` 作为正式桌面壳层与容器实现，用于承载和打包正式 `web` 前端。

#### Scenario: Desktop shell is implemented with Tauri
- **WHEN** 开发者描述正式桌面相关能力的技术承载
- **THEN** 必须将 `Tauri` 视为围绕 `web` 的桌面容器与打包层
