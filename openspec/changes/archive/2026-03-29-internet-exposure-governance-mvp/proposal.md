## Why

当前仓库已经完成了大规模架构切换，但顶层产品主语仍然停留在实现词汇附近，容易继续被 `ACG`、`DDP`、控制台页面和对象模型牵着走。进入下一阶段之前，需要先把“我们到底在解决什么现实问题、治理什么对象、用什么方法、MVP 先证明什么”压成正式定义。

## What Changes

- 为产品建立一版顶层定义，明确“互联网暴露治理”作为正式主语
- 定义核心治理对象：对外暴露实体
- 定义核心场景：对外暴露实体生命周期治理
- 定义 MVP 边界：先证明一个入口型对外暴露实体可以被登记、校验、观察、收敛和回收

## Capabilities

### New Capabilities
- `internet-exposure-governance`: 定义产品顶层主语、治理对象、核心场景与 MVP 边界

### Modified Capabilities
None.

## Impact

- `openspec/changes/internet-exposure-governance-mvp/*`
- 后续将影响 `ACG / DDP` 的角色重述、对象模型、控制台主视角和业务路线图
