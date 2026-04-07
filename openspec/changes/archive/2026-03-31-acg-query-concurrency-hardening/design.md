## Context

当前 ACG 的写模型已经逐步清晰：

- `AcgConfig`
- `AcgUpstreamTarget`
- `AcgConfig` 通过 `upstream_id` 引用上游对象

但读模型仍然不稳定：

- `api` 层负责把 `AcgConfig` 和 `AcgUpstreamTarget` join 成 DTO
- `core` 只暴露写模型对象
- 状态流转路径在实现上仍然混杂对外部对象的即时读取

这会导致 `core / api / ffi` 的边界再次漂移，因为 adapter 层不得不理解领域对象之间的组合关系。

## Goals / Non-Goals

**Goals:**

- 让 ACG 配置的组装读模型回到 `core`
- 让 `api` 成为纯 contract/adapter，而不是 join 逻辑持有者
- 让 ACG 状态流转实现更清晰，不依赖嵌套式跨 store 读取

**Non-Goals:**

- 本轮不重构整个 `core/service.rs` 文件切片
- 本轮不处理 UI 本地状态架构
- 本轮不改变 REST/server function 的外部 HTTP 形状

## Decisions

### 1. 在 `core` 中增加 `AcgConfigView`

`AcgConfigView` 作为 ACG 的稳定读模型，包含：

- 配置本身字段
- 上游对象的摘要字段

这样 adapter 层无须再自己理解 join 规则。

### 2. `api` DTO 从 `AcgConfigView` 转换

`api` 层保留 DTO，但 DTO 的来源改为：

- `impl From<intuitionlab_core::AcgConfigView> for AcgConfigDto`

这样 `api` 回到“输入解析 + 错误映射 + DTO 变换”的职责边界。

### 3. ACG 状态流转改为“先快照、再验证、再提交”

`transition_acg_config_status` 不再在持有配置写锁时再去读取上游对象。

实现策略：

- 先读取当前配置快照
- 若需要进入 `Ready`，先基于快照获取 upstream target 并验证
- 再回到配置写锁提交状态变更
- 若中间对象已变化，则重试或重新判断

这样可以减少跨 store 锁耦合，让代码路径更容易证明正确。

## Risks / Trade-offs

- [新增 view 类型] → 会增加一层模型，但这是必要的读写分离
- [状态流转实现更长] → 代码行数略增，但职责边界更清楚
- [暂未拆文件] → 大文件问题仍在，但先把边界归位更重要

## Migration Plan

1. 定义 `acg-config-query-view` artifacts
2. 在 `core` 中增加 view 类型和查询函数
3. 改造 `api` 使用 `core` 读模型
4. 调整 ACG 状态流转实现
5. 运行 `cargo check` 与 smoke

## Open Questions

- 下一轮是否把 ACG/ DDP 用例从 `core/service.rs` 中拆成独立子模块
