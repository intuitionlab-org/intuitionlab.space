## ADDED Requirements

### Requirement: Backend handle is the primary FFI concept
FFI SHALL 将 backend handle 作为宿主层交互的主概念，而不是把“启动 HTTP 服务”作为 C API 的核心语义。

#### Scenario: Recommended naming centers backend handle
- **WHEN** 开发者阅读 FFI 头文件
- **THEN** 应能看到以 backend handle 为中心的打开/关闭命名，而不仅是 `start/stop`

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
