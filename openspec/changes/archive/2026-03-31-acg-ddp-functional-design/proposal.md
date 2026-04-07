## Why

当前项目已经建立了 ACG 与 DDP 的基本控制面骨架，但两个服务的“真正产品功能”仍停留在最小对象 CRUD。继续实现前，必须先明确它们各自解决的用户问题、核心对象和第一阶段能力边界，否则后续代码和页面都会建立在模糊语义上。

## What Changes

- 基于公开资料调研，为 ACG 建立清晰的控制面产品功能模型
- 基于公开资料调研，为 DDP 建立清晰的欺骗防御平台功能模型
- 明确结合国内现实后的优先需求点，避免功能设计落入“技术正确但商业无用”
- 明确两个服务的用户任务、核心对象、能力分层和后续实现优先级

## Capabilities

### New Capabilities

- `acg-control-plane`: 定义应用控制网关作为接入控制面的产品功能边界与核心能力
- `ddp-platform`: 定义欺骗防御平台作为资源编排与观测运营平台的功能边界与核心能力

### Modified Capabilities

None.

## Impact

- `openspec/changes/acg-ddp-functional-design/*`
- 后续将影响 `crates/core`、`crates/api`、`crates/ui`、`crates/ffi` 的实现优先级
