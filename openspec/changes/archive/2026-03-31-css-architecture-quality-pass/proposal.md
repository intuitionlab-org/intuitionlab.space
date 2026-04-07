## Why

当前 UI 视觉已经有明确方向，但 `site.css` 内部仍有一批高频重复的 panel 样式和页面级长类串。继续迭代下去，如果不先做一次样式系统收口，后续 CSS 会越来越难维护，也更容易在小改动时引入视觉漂移。

## What Changes

- 为常见 panel / empty state 引入更稳定的基础语义类
- 减少服务页中重复出现的长样式串，改为复用统一类名
- 重新梳理 `site.css` 中的样式块结构，增强可读性与后续维护性

## Capabilities

### New Capabilities

- `css-style-system`: 约束站点样式系统的基础 surface 语义、重复样式复用与 CSS 结构可维护性

### Modified Capabilities

None.

## Impact

- `crates/ui/assets/site.css`
- `crates/ui/src/components/*`
- `crates/ui/src/features/acg/system/*`
- `crates/ui/src/features/ddp/system/*`
- `openspec/changes/css-architecture-quality-pass/*`
