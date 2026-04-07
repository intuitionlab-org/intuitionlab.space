## Why

当前控制台已经具备最小可用链路，但首页仍偏“目录页”而不是“工作台”。对真实使用者来说，最重要的信息不是只有服务列表，而是当前应该做什么、最近发生了什么、哪些入口最值得直接进入。

## What Changes

- 将控制台首页从服务卡片聚合页提升为轻量 dashboard，增加操作焦点、快捷动作、服务脉搏与最近活动
- 为首页增加更直接的控制台入口层，让产品叙事从“服务介绍”自然衔接到“操作面”
- 提炼一组新的 UI 组件和样式，用于承载动作卡片、活动时间线和服务状态摘要

## Capabilities

### New Capabilities

- `platform-console-dashboard`: 定义平台控制台首页应提供的摘要、活动与快捷动作体验

### Modified Capabilities

None.

## Impact

- `crates/ui/src/pages/home.rs`
- `crates/ui/src/pages/console.rs`
- `crates/ui/src/components/*`
- `crates/ui/assets/site.css`
- `openspec/changes/platform-console-ux-iteration/*`
