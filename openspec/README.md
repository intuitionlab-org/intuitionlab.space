# OpenSpec 设计与研发入口

本目录是项目在 **OpenSpec 范式** 下的设计与研发主入口。

长期稳定的架构约束不直接写在本目录里，而是首先受 [`ARCHITECTURE.md`](/workspace/ARCHITECTURE.md) 约束。

从现在开始，以下内容应统一落在 `openspec/`：

- 架构设计
- 工程设计
- 变更提案
- 设计任务
- 规格同步与归档

## 目录说明

- `config.yaml`
  OpenSpec 配置文件
- `changes/`
  所有 change 的 proposal / design / tasks 工件

## 当前基础架构设计

长期架构总纲：

- [`/workspace/ARCHITECTURE.md`](/workspace/ARCHITECTURE.md)

已建立的基础架构 change：

- [`changes/project-foundation-architecture/proposal.md`](/workspace/openspec/changes/project-foundation-architecture/proposal.md)
- [`changes/project-foundation-architecture/design.md`](/workspace/openspec/changes/project-foundation-architecture/design.md)
- [`changes/project-foundation-architecture/tasks.md`](/workspace/openspec/changes/project-foundation-architecture/tasks.md)
- [`changes/formal-platform-cutover/proposal.md`](/workspace/openspec/changes/formal-platform-cutover/proposal.md)
- [`changes/formal-platform-cutover/design.md`](/workspace/openspec/changes/formal-platform-cutover/design.md)
- [`changes/formal-platform-cutover/tasks.md`](/workspace/openspec/changes/formal-platform-cutover/tasks.md)

## 与 legacy/ 的关系

`legacy/` 目录用于放置已经退出正式主线、但暂时仍需保留参考价值的资产，例如：

- 旧 Dioxus UI
- 旧设计文档
- 原型与旧示例
- 已退休的实验性配置

`legacy/` 不是架构设计、工程设计或正式实现的主目录；这些内容应继续落在 `openspec/`、正式 runtime 目录和当前代码中。

## 与 ARCHITECTURE.md 的关系

- `ARCHITECTURE.md`：定义长期稳定、强约束的架构边界
- `openspec/`：定义具体 change 的 proposal、design、tasks 与 spec delta

若 change 涉及长期架构，应先与 `ARCHITECTURE.md` 对齐，再在 OpenSpec 中展开实现设计。
