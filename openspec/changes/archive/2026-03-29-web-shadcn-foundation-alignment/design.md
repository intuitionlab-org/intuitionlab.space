## Context

当前 `web/` 已经有稳定的 Next.js 结构和自定义视觉风格，但它并没有真正进入 `shadcn` 阶段：

- 缺少标准 shadcn 依赖和 `components.json`
- 缺少共享的 `cn` 工具
- 基础 `button / card` 只是手写 Tailwind 包装
- 共享页面组件没有形成真正的 shadcn 基础层消费

因此现在的问题不是“页面好不好看”，而是实现与设计承诺不一致。

## Goals / Non-Goals

**Goals:**

- 为 `web/` 建立最小但真实的 shadcn 基础层
- 让共享页面组件真实消费这层能力
- 保持当前正式 Web 的视觉语言不被模板化重置

**Non-Goals:**

- 不在本轮一次性引入大批 shadcn 组件
- 不重做现有页面的信息架构
- 不把当前 UI 主题替换为 shadcn 默认主题

## Decisions

### 1. 采用“最小真实 shadcn”而不是 CLI 批量铺满

本 change 只引入当前已被正式页面共享消费的最小基础集合：

- `button`
- `card`
- `badge`
- `alert`
- `cn` 工具

这样做的原因：

- 先修正“是否真的用了 shadcn”的一致性问题
- 避免在一次整改中无边界扩张组件面

### 2. 保留现有视觉语言，改的是基础实现方式

组件会采用 shadcn 的组织方式与依赖模式，但继续沿用当前项目的色彩、圆角和字体设定。

### 3. 通过共享组件落地，而不是只在 `ui/` 目录里放空组件

仅添加 `ui/` 组件不算完成；必须把首页和共享卡片/反馈组件切换到这层能力。

## Risks / Trade-offs

- [最小集合看起来不够“全”] → 目标是先实现真实性，而不是一次性铺满
- [现有手写样式与 shadcn 组织方式混用] → 先把共享基础层收敛，再逐步扩展
- [依赖增加] → 只引入当前真实需要的最小运行时依赖

## Migration Plan

1. 引入 shadcn 基础依赖、配置和 `cn` 工具
2. 重建 `button / card / badge / alert`
3. 切换首页、banner 和共享卡片组件
4. 运行 lint/build 验证

## Open Questions

- 后续是否把筛选 UI、表单 UI 也逐步收敛到 shadcn 组件层
