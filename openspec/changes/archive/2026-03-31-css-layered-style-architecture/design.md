## Context

当前项目已经不是“小型单页样式”阶段，而是具备：

- 官网首页
- 服务目录
- 平台控制台
- 多个服务级 system 页面

在这个复杂度下，把所有样式继续放在 `site.css` 会带来三个问题：

1. 修改顺序与覆盖关系难以推导
2. 页面与组件边界不清晰
3. utility 类使用和定义容易脱节

## Goals / Non-Goals

**Goals:**

- 建立清晰的 CSS 分层目录
- 保留单一入口 URL，避免改动页面引用方式
- 用明确层级控制 cascade 顺序
- 顺手补齐高频缺失 utility，避免样式假象

**Non-Goals:**

- 不引入新的 CSS 框架
- 不重做视觉设计
- 不把现有语义类全面改写为原子类

## Decisions

### 1. 保留 `site.css` 作为公共入口

页面仍然只引用 `/assets/site.css`，但 `site.css` 本身不再承载所有规则，而是作为 manifest 负责导入分层文件。这样既保留稳定入口，又让内部结构清晰。

### 2. 使用显式 `@layer` 顺序

入口文件统一声明：

- `tokens`
- `base`
- `utilities`
- `layout`
- `components`
- `features`

这样后续任何样式调整都能明确地知道自己处于哪一层，而不是依赖“谁写在文件更下面”。

### 3. 目录按职责拆分

采用以下结构：

- `foundation/`
- `layout/`
- `components/`
- `features/`

其中：

- `foundation` 放变量、基础规则、utility
- `layout` 放站点骨架和通用布局
- `components` 放通用交互与 surface 组件
- `features` 放首页、平台页、服务内工作台等强页面语义样式

### 4. 补齐缺失 utility

在拆分过程中发现页面内存在一批已使用但未完整定义的 utility 类。与其继续容忍“类名看起来存在、实际没生效”，不如在 `foundation/utilities.css` 中显式补齐。

## Risks / Trade-offs

- [文件数增加] → 通过单一入口和分层目录抵消复杂度
- [导入顺序出错] → 用显式 `@layer` 固定顺序
- [浏览器请求数增加] → 当前阶段以维护性优先；后续如需优化可再做 bundling

## Migration Plan

1. 创建分层目录和入口清单
2. 按职责迁移样式区块
3. 补齐缺失 utility
4. 更新 smoke 验证

## Open Questions

- 暂无。本轮先稳定分层和可维护性。
