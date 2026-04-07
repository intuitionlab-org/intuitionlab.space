## Why

当前正式 `web/` 已经为列表页引入了 export-compatible 的 query-state runtime fetch，但平台 summary、runtime banner 和 console/service pulse 仍主要依赖构建期产物。这样会让静态导出的 Web/Desktop 页面在启动后继续显示过期或离线摘要，即使 live API 已经可用。

## What Changes

- 为正式 Web/Desktop 前端增加 runtime summary hydration 能力，使静态导出页面在加载后能回到 live API
- 将 runtime banner、console pulse 和服务页摘要从构建期快照收敛到统一的 hydrated summary source
- 明确静态导出下的 loading / degraded / live 三态，避免 build-time fallback 被误当成当前平台状态

## Capabilities

### New Capabilities
- `runtime-summary-hydration`: 定义静态导出前端在运行期回补 live platform summary 的能力

### Modified Capabilities
- `web-product-runtime`: 正式 Web 前端需要在静态导出兼容前提下回到 live API summary
- `desktop-shell-runtime`: 作为 `web` 打包层的桌面壳需要在运行期恢复共享 summary 状态
- `platform-console-dashboard`: 平台控制台首页的 pulse 与 recent activity 需要基于 hydrated summary 展示

## Impact

- `web/lib/platform-summary.ts` 与相关客户端 summary source
- `web/app/components/runtime-banner.tsx`、服务页/控制台页摘要组件
- `desktop` 所依赖的 `web` 静态导出行为
- OpenSpec 主 specs 中的 Web、Desktop 与 console dashboard 运行时要求
