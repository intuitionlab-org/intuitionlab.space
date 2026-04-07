## Why

平台首页已经有了工作台感，但具体到 ACG 和 DDP 各自的 system 页面，仍然更像“统计块 + 表单 + 列表”的第一阶段骨架。用户进入服务内部后，仍缺少明确的操作焦点、常用模板和更顺手的结构化引导。

## What Changes

- 将 ACG 与 DDP 的 overview 页提升为服务级 workspace，加入阶段摘要、操作焦点和更清晰的服务内路径
- 将 ACG 配置页与 DDP 资源页升级为“表单 + 常用模板/原型 + 运行摘要”的轻量工作面
- 提炼一组新的共享组件与样式，用于服务级 hero、清单和模板操作

## Capabilities

### New Capabilities

- `service-system-workspace`: 定义服务级 system 页面应提供的工作台体验、模板入口和结构化引导

### Modified Capabilities

None.

## Impact

- `crates/ui/src/components/*`
- `crates/ui/src/features/acg/system/*`
- `crates/ui/src/features/ddp/system/*`
- `crates/ui/assets/site.css`
- `openspec/changes/service-system-workspace-iteration/*`
