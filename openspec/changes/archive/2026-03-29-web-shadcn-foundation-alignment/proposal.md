## Why

当前 `web/` 的正式实现虽然已经使用了 `Next.js`，但 `shadcn` 仍停留在文档承诺层：仓库里没有标准的 shadcn 基础依赖、没有 `components.json`、也没有实际被共享页面消费的 shadcn 组件。这让“设计说用了 shadcn、实现其实只是手写 Tailwind 组件”出现了明确偏差。

## What Changes

- 为 `web/` 引入最小但真实的 shadcn 基础层，包括 `components.json`、`cn` 工具和标准 UI 依赖
- 以 shadcn 方式重建基础 `button / card / badge / alert` 组件
- 将首页与共享展示组件切换到这些 shadcn 基础组件，确保它们不是“装了不用”

## Capabilities

### New Capabilities
- `web-shadcn-foundation`: 定义 `web/` 中可被正式页面共享消费的 shadcn 基础组件层

### Modified Capabilities
- `web-product-runtime`: 正式 Web 前端不只声明 `shadcn`，还必须在实现中真实消费它

## Impact

- `web/package.json` 与 Node 依赖
- `web/components.json`
- `web/lib/utils.ts`
- `web/app/components/ui/*`
- 首页与共享页面组件
