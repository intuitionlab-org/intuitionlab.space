## Context

当前 `crates/core/src/service.rs` 同时承载：

- insight 查询
- ACG upstream/config 用例
- DDP resource/event/incident 用例
- 一批共享 helper
- ACG 测试

这会带来两个直接问题：

- 单文件职责边界过宽，领域逻辑难以扫描
- 后续继续扩对象时，每次都要在同一大文件上叠加改动

## Goals / Non-Goals

**Goals:**

- 按领域拆分 `service` 模块
- 保持 `core` 对外导出的函数名和调用方式稳定
- 把测试与 helper 尽量放回对应领域

**Non-Goals:**

- 不改变任何现有对外行为
- 不重构 `backend.rs` 或 `lib.rs` 的公开 API 形状
- 不在本轮继续重构 `entity.rs`

## Decisions

### 1. 采用 `service/mod.rs + 子模块` 结构

拆分为：

- `service/insights.rs`
- `service/acg.rs`
- `service/ddp.rs`
- `service/util.rs`

`service/mod.rs` 只负责：

- 声明模块
- re-export 对外 use case

### 2. 共享 helper 只保留最小公共集

真正跨领域复用的 helper 放到 `util.rs`，例如：

- `slugify`
- `now_timestamp_string`

其余 helper 尽量留在各自领域模块内，避免重新形成“工具箱大文件”。

### 3. ACG 测试移动到 `service/acg.rs`

当前测试只覆盖 ACG，放在 ACG 模块中更符合领域边界，也减少顶层 `mod.rs` 的噪音。

## Risks / Trade-offs

- [重构范围较大] → 但仅做文件切片，不改外部行为，风险可控
- [helper 放错层会再次耦合] → 只提取最小公共 helper，避免过度抽象
- [re-export 面可能遗漏] → 通过 `cargo check` 和 smoke 验证导出稳定性

## Migration Plan

1. 定义 change artifacts
2. 创建 `service/` 子模块结构
3. 迁移领域函数与测试
4. 保持 `lib.rs` 对外导出稳定
5. 运行 `cargo check` 与 smoke

## Open Questions

- 后续是否继续对 `entity.rs` 做相同层级的领域拆分
