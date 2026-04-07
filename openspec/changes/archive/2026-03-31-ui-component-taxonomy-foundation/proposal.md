## Why

当前 `crates/ui/src/components` 仍然是扁平目录，里面混放了基础单元、反馈组件、页面壳和页面模式组件。随着项目持续迭代，这会让“哪些东西应该进入基础组件库、哪些应该留在 feature 内”越来越模糊。

## What Changes

- 为 UI 组件建立一套分层命名和目录规范
- 明确 `primitive / feedback / shell / pattern / feature` 这些共享名词的边界
- 对现有 `components/` 做一轮最小但真实的目录重组，作为规范下的预期效果预览

## Capabilities

### New Capabilities

- `ui-component-taxonomy`: 定义 UI 基础组件的共享名词、边界与目录组织方式

### Modified Capabilities

None.

## Impact

- `openspec/changes/ui-component-taxonomy-foundation/*`
- `crates/ui/src/components`
