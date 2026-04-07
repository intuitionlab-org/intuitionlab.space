## Context

当前 `core` 层已经完成了一轮 `service` 模块切片，但实体层仍然停留在单文件：

- insights 类型
- ACG 实体与输入模型
- DDP 实体与输入模型

这与 `service` 层已经建立起来的领域边界不匹配，也会让后续继续扩实体时再次回到“所有东西都往同一个文件里放”的路径。

## Goals / Non-Goals

**Goals:**

- 按领域拆分 `entity` 模块
- 保持 `core` 对外导出的实体类型稳定
- 让实体层的结构与 service 层的领域边界一致

**Non-Goals:**

- 不改变任何实体字段或序列化行为
- 不在本轮继续重构 `state.rs`
- 不调整现有业务规则与 use case

## Decisions

### 1. 采用 `entity/mod.rs + 子模块` 结构

拆分为：

- `entity/insights.rs`
- `entity/acg.rs`
- `entity/ddp.rs`

`entity/mod.rs` 只负责声明模块并 re-export。

### 2. 只按领域切片，不抽公共 enum 工具层

本轮不额外引入 `entity/common.rs` 之类的公共层。原因是：

- 当前复用还不高
- 过早抽公共层会重新制造横向耦合

### 3. 保持 `lib.rs` 导出名称不变

外部 crate 仍然通过 `intuitionlab_core::{...}` 使用原有实体类型，不因为内部切片而改变导入方式。

## Risks / Trade-offs

- [文件数变多] → 但每个文件职责更清晰
- [切片收益不如功能直观] → 但这是防止实体层持续膨胀的必要维护
- [后续还需继续切其他层] → 这是预期中的逐层收敛，而不是一次性大重构

## Migration Plan

1. 定义 change artifacts
2. 创建 `entity/` 子模块结构
3. 迁移领域实体定义
4. 保持 `lib.rs` 导出稳定
5. 运行 `cargo check` 与 smoke

## Open Questions

- 后续是否把 `state.rs` 也按领域 store 拆分
