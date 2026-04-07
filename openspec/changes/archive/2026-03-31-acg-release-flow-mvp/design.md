## Context

当前 ACG 已经有环境、路径模式和状态字段，但还缺少一个关键能力：用户无法通过控制面明确地把配置推进到“可交付”或“已停用”状态。  
如果继续把状态只当成录入字段，控制面就还是配置表单，而不是发布前控制面。

## Goals / Non-Goals

**Goals:**

- 为 ACG 提供最小可操作的发布语义
- 让 `Ready` 成为经过校验的状态，而不是纯文本
- 让控制台直接提供“就绪 / 停用”动作

**Non-Goals:**

- 不做完整 release 版本系统
- 不做审批流
- 不做灰度和回滚编排

## Decisions

### 1. MVP 先只支持三种状态流转

- `Draft -> Ready`
- `Ready -> Disabled`
- `Disabled -> Ready`

这样已经足以表达：

- 新建配置
- 交付前准备完成
- 临时停用
- 再次启用

### 2. Ready 转换必须经过校验

从 `Draft` 或 `Disabled` 进入 `Ready` 时，必须重新执行最小可交付校验。

### 3. 不支持从 Ready 直接回 Draft

MVP 阶段先保持状态流转简单，避免引入“回退语义”和“版本语义”混合的问题。

## Risks / Trade-offs

- [状态流转仍偏薄] → 这正是 MVP 边界，先把最小交付语义跑通
- [用户想回 Draft] → 后续可通过编辑 + 再 Ready 解决，本轮先不引入回退
- [发布语义和版本语义混淆] → 本轮明确只做状态流转，不做 release object

## Migration Plan

1. 固化 change 工件
2. 在 `core` 中增加状态流转用例
3. 在 `api` 中暴露状态流转操作
4. 在 `ui` 中增加最小发布动作按钮

## Open Questions

- 未来是否引入 `Archived` 状态
