## Purpose

定义 `desktop/` 如何作为 `web` 的 Tauri 打包/容器层存在。

## Requirements

### Requirement: Desktop shell is implemented with Tauri
系统 SHALL 在 `desktop/` 中提供用于承载和打包 `web` 的 `Tauri` 壳层。

#### Scenario: Desktop shell has dedicated Tauri project
- **WHEN** 开发者查看桌面相关实现
- **THEN** 必须能看到独立的 `Tauri` 壳层工程，且它的职责是围绕 `web` 做桌面容器与打包

### Requirement: Desktop reuses the formal web frontend code
`desktop` SHALL 复用正式 `web` 前端本身；它不是独立业务前端，只是 `web` 的 Tauri 打包层。

#### Scenario: Desktop points to web frontend assets
- **WHEN** 桌面壳层进入开发或打包流程
- **THEN** 它必须指向正式 Web 前端的 dev/build 产物，而不是一套独立实现

### Requirement: Desktop inherits backend access through the web frontend
`desktop` SHALL 通过其承载的 `web` 前端访问共享 HTTP API，而不是单独定义自己的业务边界；即使它复用的是静态前端产物，也必须在运行期恢复当前 summary 与 pulse 状态。

#### Scenario: Desktop packages web API usage
- **WHEN** 桌面端请求业务数据或执行业务动作
- **THEN** 实际的业务访问路径必须来自其承载的 `web -> api -> core` 链路

#### Scenario: Desktop static frontend hydrates live summary
- **WHEN** 桌面壳加载静态前端产物并连接到 live API
- **THEN** summary、banner 和 console pulse 相关视图必须在运行期刷新为当前状态
