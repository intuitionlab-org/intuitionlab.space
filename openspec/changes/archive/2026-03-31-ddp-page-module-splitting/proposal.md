## Why

平台控制台页和 ACG system 页已经完成 support 切片，但 DDP 的 resources/events/incidents 页面仍然把 grouping、reset 和轻量辅助逻辑堆在页面文件中。继续放着不管，会让两条服务线的 UI 结构质量继续失衡。

## What Changes

- 为 DDP system 页抽离统一的 support 模块
- 将 resources/events/incidents 页中的 grouping 和表单辅助逻辑移出页面主体
- 保持现有页面入口、路由与交互行为不变

## Capabilities

### New Capabilities

- `ddp-page-support-boundaries`: 定义 DDP system 页面渲染层与支撑逻辑的模块边界

### Modified Capabilities

None.

## Impact

- `openspec/changes/ddp-page-module-splitting/*`
- `crates/ui`
