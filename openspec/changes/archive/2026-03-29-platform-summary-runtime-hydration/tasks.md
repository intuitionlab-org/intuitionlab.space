## 1. Runtime Summary Source

- [x] 1.1 为 `web/lib/platform-summary.ts` 建立客户端 runtime hydration source，并定义 loading / degraded / live 状态
- [x] 1.2 让静态导出页面在 hydration 后通过正式 API 回补当前 platform summary

## 2. Surface Adoption

- [x] 2.1 迁移 `runtime-banner`，使其消费共享 hydrated summary source
- [x] 2.2 迁移首页、服务页与控制台首页的 pulse / summary 卡片，使其不再停留在构建期 snapshot

## 3. Verification

- [x] 3.1 验证 `npm run build:web`
- [x] 3.2 验证 `npm run build:web:desktop`
- [x] 3.3 补充必要的前端回归检查，确认 hydration 状态不会误报为空平台

已验证：

- `npm run lint:web`
- `npm run build:web`
- `npm run build:web:desktop`
- `npm run check:web:runtime-summary`
