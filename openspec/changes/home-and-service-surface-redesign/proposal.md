## Why

当前首页仍偏“运行态摘要页”，`/services` 仍偏“服务卡片目录”。这不足以作为新阶段的正式产品入口，也没有为后续服务级工作台建立稳定的导航壳层。

## What Changes

- 重做正式官网首页，使其成为清晰的产品入口页，而不是 summary 卡片集合。
- 将 `/services` 重做为单页应用式能力导航壳层，采用左侧图标加名称的一级按钮。
- 一级能力按钮点击后触发侧滑子菜单，用于承载能力内的子页面与工作台入口。
- 服务页不再直接体现底层产品形态，而优先表达用户当前可以使用的能力。
- 统一首页与服务页的视觉语言、入口层次与控制台续接路径。

## Capabilities

### New Capabilities
- `web-home-surface`: 定义正式首页的信息结构、入口层次与叙事骨架
- `service-capability-shell`: 定义服务页的能力导向 SPA 壳层、侧边导航与侧滑子菜单行为

### Modified Capabilities
- `web-product-runtime`: 首页与 `/services` 入口路由的正式行为将升级为新的页面壳层
- `user-needs-experience`: 首页与服务页对用户问题、结果路径和操作入口的表达方式将发生变化

## Impact

- 影响 `web/app/page.tsx` 与首页相关组件
- 影响 `web/app/services/page.tsx` 与服务页相关组件
- 可能新增服务壳层组件、导航状态组件与图标资源
- 影响首页、服务页的中英文文案组织
