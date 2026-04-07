## Purpose

定义 core 运行时初始化与领域用例的分离边界。

## Requirements

### Requirement: Runtime bootstrap is separated from domain use cases
`core` SHALL 将运行时初始化逻辑与领域用例逻辑分开组织，避免单个模块同时承担系统启动和业务用例两类责任。

#### Scenario: Bootstrap lives outside domain service module
- **WHEN** 开发者查看 core runtime 初始化实现
- **THEN** `AppState` 的构建、seed 和 analytics 初始化不得继续直接定义在领域用例模块中

### Requirement: External bootstrap behavior remains stable
运行时初始化实现迁移后，`AppBackend::boot` 和依赖它的适配层 SHALL 保持现有行为不变。

#### Scenario: Backend boot still constructs usable state
- **WHEN** `AppBackend::boot` 被调用
- **THEN** 系统仍必须完成数据目录准备、seed、analytics 初始化和 `AppState` 构建

#### Scenario: API and FFI boot path remains unchanged
- **WHEN** `ui`、`api` 或 `ffi` 通过 backend 启动运行时
- **THEN** 不得因为 runtime 模块重组而改变外部调用方式
