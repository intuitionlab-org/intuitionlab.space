## Purpose

定义静态导出前端在运行期回补 live platform summary 的共享能力。

## Requirements

### Requirement: Static-exported product surfaces can hydrate platform summary at runtime
系统 SHALL 允许静态导出的正式前端在运行期从 live API 回补 platform summary，而不是永久停留在构建期快照。

#### Scenario: Exported page replaces build-time snapshot after hydration
- **WHEN** 静态导出的 Web 或 Desktop 页面在运行环境中连接到 live API
- **THEN** 页面必须在 hydration 后刷新为当前 platform summary，而不是继续展示构建期 fallback 数据

### Requirement: Runtime summary exposes explicit loading and degraded states
系统 SHALL 为 runtime summary hydration 提供明确的 loading、degraded 和 live 状态表达。

#### Scenario: Summary state is explicit before live data arrives
- **WHEN** 页面刚加载且 runtime summary 尚未完成 hydration
- **THEN** UI 必须展示明确的 loading 或 degraded 状态，而不是把空数据误呈现为平台当前事实

### Requirement: Runtime summary is shared across banner and pulse surfaces
系统 SHALL 让 runtime banner、console pulse 和服务页摘要消费同一份 hydrated summary source。

#### Scenario: Shared summary updates multiple surfaces together
- **WHEN** hydrated summary 成功拉取到新的 live 数据
- **THEN** runtime banner、console pulse 与服务页摘要必须基于同一份更新后的 summary 同步渲染
