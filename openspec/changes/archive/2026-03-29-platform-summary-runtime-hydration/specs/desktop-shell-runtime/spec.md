## MODIFIED Requirements

### Requirement: Desktop uses the shared API as its business boundary
作为 `web` 打包层的桌面壳 SHALL 通过其承载的正式前端恢复共享 HTTP API 状态；即使它复用的是静态前端产物，也必须在运行期恢复当前 summary 与 pulse 状态。

#### Scenario: Desktop packages backend capability through web
- **WHEN** 桌面端请求业务数据或执行业务动作
- **THEN** 它的业务访问必须来自所承载的 `web -> api -> core` 链路

#### Scenario: Desktop static frontend hydrates live summary
- **WHEN** 桌面壳加载静态前端产物并连接到 live API
- **THEN** summary、banner 和 console pulse 相关视图必须在运行期刷新为当前状态
