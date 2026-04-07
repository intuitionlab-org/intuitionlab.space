## Purpose

定义平台服务在内部标识、路由、HTTP contract 与验证资产上的统一规则。

## Requirements

### Requirement: Canonical service identifiers
平台 SHALL 为每个正式服务定义唯一规范内部标识，并在路由、feature 目录、服务目录元数据与 HTTP contract 中统一使用该标识。当前正式标识 MUST 为 `acg` 和 `ddp`。

#### Scenario: Service catalog exposes canonical identifiers
- **WHEN** UI 构建服务目录与控制台入口
- **THEN** 服务元数据中的标识必须使用 `acg` 或 `ddp`

#### Scenario: Feature routing uses canonical identifiers
- **WHEN** 用户访问服务介绍页或控制台页
- **THEN** 路由路径必须使用 `/services/acg`、`/services/ddp`、`/console/acg`、`/console/ddp` 及其子路径

### Requirement: HTTP contract follows canonical identifiers
平台 SHALL 通过与规范服务标识一致的 REST/server-function 路径暴露标准 HTTP contract，并使用 JSON DTO 作为创建类接口的输入模型。

#### Scenario: ACG config endpoints use canonical path
- **WHEN** 客户端访问应用控制网关配置接口
- **THEN** 系统必须通过 `/api/acg/configs` 及 `/api/acg/configs/{id}` 提供创建、查询和删除能力

#### Scenario: DDP resource endpoints use canonical path
- **WHEN** 客户端访问欺骗防御平台资源接口
- **THEN** 系统必须通过 `/api/ddp/resources` 及 `/api/ddp/resources/{id}` 提供创建、查询和删除能力

#### Scenario: Create endpoints accept DTO JSON
- **WHEN** 客户端创建 ACG 配置或 DDP 资源
- **THEN** REST 与 server function 必须围绕单个 DTO JSON 请求体进行交互，而不是散列参数

### Requirement: Verification assets use canonical identifiers
项目 SHALL 在文档、smoke 脚本与变更工件中使用规范服务标识，避免旧命名继续扩散。

#### Scenario: Smoke script validates canonical routes
- **WHEN** 仓库运行 smoke 回归
- **THEN** 脚本必须验证 `/services/acg`、`/services/ddp`、`/console/acg`、`/console/ddp` 及对应 API 路径

#### Scenario: Documentation references canonical identifiers
- **WHEN** 开发者阅读 README 或相关 OpenSpec change
- **THEN** 文档中的内部服务标识必须使用 `acg/ddp`
