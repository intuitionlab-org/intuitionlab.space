## Context

当前正式前端已经完成了：

- `Next.js + shadcn foundation`
- 静态导出兼容的 query state
- runtime summary hydration

但这些页面的文案仍几乎全部是英文。对当前产品语境来说，这已经不是“以后优化一下”的问题，而是正式实现与实际语言场景不符。

## Goals / Non-Goals

**Goals:**

- 为正式前端建立中英双语 locale foundation
- 提供运行期语言切换，而不是重新构建前端
- 覆盖共享组件与主要页面
- 保持静态导出和 desktop 打包可用

**Non-Goals:**

- 不在本轮引入 Next 路由级 i18n 重写
- 不处理后端 DTO 或业务数据本身的国际化
- 不在本轮翻译 metadata、sitemap 或 robots

## Decisions

### 1. 使用客户端 locale provider，而不是路由级 i18n

本 change 采用客户端 locale provider、共享文案字典和运行期切换器。

这样做的原因：

- 与当前静态导出和 desktop packaging 路径兼容
- 不需要重做现有路由结构
- 适合当前前端已经大量采用客户端 provider 的事实

### 2. 语言状态优先来源于本地选择和浏览器语言

locale provider 会：

- 默认读取本地已保存语言
- 无本地值时根据浏览器语言决定默认值
- 允许在运行期切换并持久化

### 3. 优先覆盖共享组件和主页面

本轮先覆盖：

- nav
- footer
- runtime banner
- home
- services / console index
- ACG / DDP / insights 主页面
- 404

这样做能在最少的改动面上得到真实双语体验。

## Risks / Trade-offs

- [首屏静态 HTML 仍默认英文] → hydration 后根据本地选择或浏览器语言切换；先保证静态导出稳定
- [metadata 仍为英文] → 本轮聚焦用户可见主 UI，不扩大到 SEO/i18n 路由
- [领域状态值本身为英文枚举] → 在前端展示层做本地化映射，不改 API contract

## Migration Plan

1. 建立共享文案字典与 locale provider
2. 接入语言切换器
3. 覆盖共享组件与主页面
4. 运行 lint/build 验证 Web 与 desktop 导出

## Open Questions

- 后续是否需要把 metadata 和 route-level locale 也纳入正式 i18n 范围
