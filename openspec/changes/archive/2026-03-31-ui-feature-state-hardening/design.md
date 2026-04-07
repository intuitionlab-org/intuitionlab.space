## Context

随着 ACG 与 DDP 的 system 页面变多，当前 UI 实现已经暴露出一个重复模式：

- 页面自己 `use_loader`
- 页面自己把结果复制进 `Signal<Vec<_>>`
- 页面自己 `push / retain / iter_mut` 维护列表

这在单页阶段问题不大，但在多页 system 中会带来两个后果：

- 同一 feature 的状态同步规则分散在多个页面
- 后续如果加入交叉摘要、跨页编辑或分页刷新，很难保证一致性

## Goals / Non-Goals

**Goals:**

- 给 ACG 与 DDP 的 system 区域建立 feature 级共享状态边界
- 让状态 provider 位于路由 layout，而不是页面内部
- 让页面通过 store 动作修改共享列表

**Non-Goals:**

- 不引入外部状态管理库
- 不把整站状态提升为全局 store
- 不在本轮重写表单本地状态

## Decisions

### 1. 使用嵌套路由 layout 提供 feature scope

为：

- `/console/acg/*`
- `/console/ddp/*`

分别建立嵌套路由 layout。

这些 layout 负责：

- 调用 loader 获取初始数据
- 用 `use_context_provider` 创建 store
- 通过 `Outlet` 把子页面挂在同一 feature scope 下

### 2. `state.rs` 从“返回裸 Signal”升级为“返回 store + 读写动作”

为每个 feature 定义 store，例如：

- `AcgSystemStore`
- `DdpSystemStore`

store 内部持有共享 `Signal<Vec<_>>`，对外暴露：

- 读取方法
- append / replace / remove 等最小动作

这样页面不再自己操作底层列表细节。

### 3. 页面仍保留局部表单状态

本轮只解决跨页共享列表状态，不重构：

- 表单字段输入
- 反馈 banner
- 编辑中的临时表单值

这样可以把变更范围控制在“共享数据层”，不一次动太多交互细节。

## Risks / Trade-offs

- [路由结构变复杂] → 但这是多页 system 真正需要的 feature scope
- [store 先只包列表，不包表单] → 仍会有部分页面本地状态，但边界已经明显改善
- [ACG/DDP 同时改造] → 变更面较大，但两者模式一致，适合一次收拢

## Migration Plan

1. 定义 `service-system-feature-state` 工件
2. 为 ACG/DDP 建立嵌套路由 layout
3. 在 `state.rs` 中引入 store 与动作
4. 改造页面消费 store
5. 运行 `cargo check` 与 smoke

## Open Questions

- 后续是否需要把平台控制台摘要也接到同一 feature store 之上
