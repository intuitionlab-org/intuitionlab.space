## Context

当前 research workspace 已经具备：

- field brief
- tracker
- role-specific packs
- note template
- post-interview checklist
- validation scripts

但这些资产仍分散，需要执行者自己拼成一个“访谈包”。

## Goals / Non-Goals

**Goals:**

- 给每个样本位提供一个统一的执行入口
- 在不增加复杂系统的前提下减少现场前准备摩擦

**Non-Goals:**

- 不自动修改 tracker
- 不自动创建新 note
- 不替代人工访谈判断

## Decisions

### 1. 脚本默认取下一个 prepared slot

原因：

- 最符合真实执行路径
- 可以直接和 `research:next` 配合

### 2. 输出以中文执行包优先

原因：

- 当前更接近实际访谈语境

### 3. 保留按 slot 显式指定能力

原因：

- 方便团队准备特定访谈
