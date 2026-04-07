## Why

单个 `site.css` 已经超过 1000 行，继续在一个文件里维护 foundation、layout、components 和 feature 样式会让修改成本越来越高，也会让样式顺序和复用边界越来越依赖记忆。

## What Changes

- 将 `site.css` 重构为入口清单，只负责声明样式层级和导入顺序
- 新增 `foundation / layout / components / features` 分层样式目录
- 在拆分过程中补齐一批实际使用但未完整定义的 utility 类，避免页面继续依赖“看起来像 Tailwind、实际上没生效”的类名

## Capabilities

### New Capabilities

- `css-layered-style-system`: 定义 UI 样式的分层目录、入口策略和缺失 utility 的收敛原则

### Modified Capabilities

None.

## Impact

- `crates/ui/assets/site.css`
- `crates/ui/assets/styles/**/*`
- `scripts/smoke-platform.sh`
- `openspec/changes/css-layered-style-architecture/*`
