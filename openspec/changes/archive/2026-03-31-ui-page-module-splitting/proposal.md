## Why

虽然行为上已经稳定，但 `crates/ui/src/pages/console.rs` 以及部分 ACG system 页面仍然同时承载页面渲染、文案决策、数据塑形和辅助函数。这会让页面文件继续膨胀，后续每次改一条展示逻辑都要在大文件里来回穿梭。

## What Changes

- 将平台控制台页的支撑逻辑拆到独立模块
- 将 ACG system 页中的辅助逻辑拆到独立 support 模块
- 保持现有页面路由和外部行为不变

## Capabilities

### New Capabilities

- `ui-page-support-boundaries`: 定义 UI 页面渲染层与支撑逻辑的模块边界

### Modified Capabilities

None.

## Impact

- `openspec/changes/ui-page-module-splitting/*`
- `crates/ui`
