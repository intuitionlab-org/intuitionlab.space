## Context

当前仓库已经解决了一个关键问题：列表型页面不再依赖服务器 `searchParams`，因此既能保持 Web/Desktop 静态导出，又能在运行期通过 client query state 拉取 live collection 数据。

但平台 summary 仍然停留在旧模式：

- `loadPlatformSummary()` 主要服务于服务器组件
- 在静态导出时，它只能落出构建期快照或 fallback
- runtime banner、console pulse 和服务摘要会因此与运行期 query-state 列表产生割裂

这意味着用户可能在同一页中同时看到：

- 已经从 live API 拉回来的当前列表数据
- 仍然停留在 build-time fallback 的 summary / banner

本 change 的重点是把“运行期恢复当前 summary”定义为正式能力，而不是继续依赖构建阶段幸运地拿到某份 snapshot。

## Goals / Non-Goals

**Goals:**

- 为正式 Web/Desktop 前端建立统一的 runtime summary hydration source
- 让 banner、service pulse 与 console dashboard 从同一份 hydrated summary 渲染
- 保持 `NEXT_OUTPUT_MODE=export` 可用，不回退到依赖服务端动态渲染

**Non-Goals:**

- 不在本 change 中重写所有页面的数据获取模式
- 不在本 change 中引入复杂的客户端状态管理框架
- 不在本 change 中改变后端 summary API 的业务语义

## Decisions

### 1. Summary hydration 采用客户端 runtime source，而不是恢复服务端动态渲染

正式前端继续保持 export-compatible 的静态壳层；summary 在客户端 hydration 后回补 live API。

这样做的原因：

- 与 `desktop` 的静态前端复用路径一致
- 不会把已恢复的 desktop export 能力再次打回动态渲染依赖
- 与现有 query-state collection 页面模型一致

备选方案：

- 恢复服务端动态 summary：会再次破坏 desktop 静态导出

### 2. Banner、service pulse 与 console dashboard 共享同一份 hydrated summary

本 change 不为每个页面各写一套 summary fetch；而是建立统一的 runtime source，并由多个 surface 复用。

这样做的原因：

- 避免不同页面对“loading / degraded / live”状态解释不一致
- 减少前端层重复 fetch 与重复 fallback 逻辑

### 3. Loading / degraded / live 作为正式 UI 状态，而不是隐式空数组

summary hydration 需要明确三态：

- loading: 尚未拿到运行期数据
- degraded: API 暂不可达，当前仅有 fallback
- live: 已拿到当前 summary

这样做的原因：

- build-time fallback 不应伪装成当前平台事实
- 用户需要知道当前看到的是 live 状态还是降级状态

## Risks / Trade-offs

- [客户端 hydration 会引入一次额外 fetch] → 统一 source 并限制在 summary/pulse 层，避免页面各自重复
- [静态导出页面会出现短暂 loading 状态] → 明确呈现 loading/degraded，不让用户误解为空平台
- [服务器组件与客户端 hydrated summary 会短暂不一致] → 逐步把 banner 与 pulse 切换到客户端 source，减小混用窗口

## Migration Plan

1. 为 platform summary 建立客户端 runtime source 与显式状态模型
2. 先迁移 runtime banner 与 console/service pulse
3. 验证常规 Web 构建与 desktop export 仍可通过
4. 再视情况把更多 summary 依赖点迁移到同一 source

## Open Questions

- 是否需要为 runtime summary 增加轻量轮询或手动 refresh，而不是只在首次 hydration 时加载
- home / services / console 首页是否应完全停止使用服务器 summary 快照
