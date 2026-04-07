## ADDED Requirements

### Requirement: FFI service exposure uses the formal axum carrier
FFI SHALL 在需要暴露服务能力时复用正式 `axum` carrier，而不是通过 UI runtime 间接挂出服务。

#### Scenario: Embedded service boot does not depend on UI runtime
- **WHEN** 宿主通过 FFI 启动嵌入式服务能力
- **THEN** 服务必须基于正式 `axum` carrier 启动，且实现中不得依赖 UI runtime

### Requirement: FFI remains centered on backend handle
FFI SHALL 继续以 backend handle 为宿主主概念，即使它同时支持正式服务暴露能力。

#### Scenario: Service exposure stays secondary to backend handle
- **WHEN** 开发者使用 FFI
- **THEN** backend handle 仍必须是主交互概念，而服务暴露只是附加能力
