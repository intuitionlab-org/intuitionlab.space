# 架构设计（已迁移）

本文件不再作为项目架构设计的权威来源。

项目已切换到 **OpenSpec 范式** 进行设计与开发，运行时架构、分层原则、依赖方向、迁移策略等内容，应统一落在 `openspec/` 中管理，而不是继续维护在 `design/` 目录。

当前权威位置：

- 变更设计：
  [`openspec/changes/project-foundation-architecture/design.md`](/workspace/openspec/changes/project-foundation-architecture/design.md)
- 提案：
  [`openspec/changes/project-foundation-architecture/proposal.md`](/workspace/openspec/changes/project-foundation-architecture/proposal.md)
- 任务：
  [`openspec/changes/project-foundation-architecture/tasks.md`](/workspace/openspec/changes/project-foundation-architecture/tasks.md)

迁移原则：

- `design/` 目录逐步收敛为 **UI / 内容 / Token / 原型** 资产目录
- 架构设计、工程设计、变更设计统一进入 `openspec/`
- 旧的 `design/*.md` 架构类文档不再扩写，只保留迁移提示，后续逐步删除
