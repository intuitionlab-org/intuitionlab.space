## Purpose

定义 FFI 作为宿主层入口的公开语义、命名和最小能力面。

## Requirements

### Requirement: Backend handle is the primary FFI concept
FFI SHALL 将 backend handle 作为宿主层交互的主概念，而不是把“启动 HTTP 服务”作为 C API 的核心语义。

#### Scenario: Recommended naming centers backend handle
- **WHEN** 开发者阅读 FFI 头文件
- **THEN** 应能看到以 backend handle 为中心的打开/关闭命名，而不仅是 `start/stop`

#### Scenario: Service exposure stays secondary to backend handle
- **WHEN** 开发者使用 FFI
- **THEN** backend handle 仍必须是主交互概念，而服务暴露只是附加能力

### Requirement: FFI service exposure uses the formal axum carrier
FFI SHALL 在需要暴露服务能力时复用正式 `axum` carrier，而不是通过 UI runtime 间接挂出服务。

#### Scenario: Embedded service boot does not depend on UI runtime
- **WHEN** 宿主通过 FFI 启动嵌入式服务能力
- **THEN** 服务必须基于正式 `axum` carrier 启动，且实现中不得依赖 UI runtime

### Requirement: Legacy start/stop remains compatible
FFI SHALL 保持现有 `start/stop` 调用方式兼容，避免破坏已有调用方。

#### Scenario: Existing start API still works
- **WHEN** 现有调用方继续使用 `intuitionlab_start` 与 `intuitionlab_stop`
- **THEN** 运行时行为不得回退

### Requirement: Documentation clarifies minimal FFI surface
FFI 文档 SHALL 明确当前 C API 是最小宿主公开面，而不是完整 HTTP contract 的镜像。

#### Scenario: Header explains current scope
- **WHEN** 开发者阅读 `intuitionlab.h`
- **THEN** 文档必须说明当前公开面围绕 backend handle 和少量宿主必需能力，而不是全部 API
