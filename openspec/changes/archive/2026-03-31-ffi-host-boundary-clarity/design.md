## Context

当前 FFI 有两个明显问题：

1. 头文件和实现都在强调“同一 backend handle 同时带出 HTTP 接口”
2. 公开函数却仍以 `intuitionlab_start` / `intuitionlab_stop` 命名

这会让调用方更容易把它理解成“起一个服务”，而不是“打开一个 backend context”。同时，当前 FFI 公开面只有 insights 相关函数，本身也说明它还不是完整 API 镜像层。

## Goals / Non-Goals

**Goals:**

- 让 `backend handle` 成为 C API 的主概念
- 保持现有 `start/stop` 兼容，不破坏已有调用方
- 明确当前 FFI 只暴露最小宿主必需能力

**Non-Goals:**

- 不在本轮把 ACG / DDP 全量暴露到 C
- 不改变当前 backend 启动时内部拉起 HTTP 的行为
- 不做破坏性 ABI 重命名

## Decisions

### 1. 增加 `backend_open` / `backend_close` 语义别名

保留 `intuitionlab_start` / `intuitionlab_stop`，同时新增更清晰的 `intuitionlab_backend_open` / `intuitionlab_backend_close` 别名。这样新调用方可以使用更符合直觉的命名，旧调用方不受影响。

### 2. 文档明确“HTTP 是 backend 的内部暴露方式”

头文件与 README 不再把 FFI 描述成“启动 HTTP 服务的包装器”，而是强调：

- 调用方拿到的是 backend handle
- HTTP 接口是否对外可访问是 backend 运行时的内部行为
- FFI 本身仍然直接调用 core

### 3. 当前 FFI 继续保持最小公开面

本轮不扩 API 面，只把边界和语义说清。这样可以避免在没有明确宿主需求前，盲目把 HTTP contract 镜像成整套 C ABI。

## Risks / Trade-offs

- [别名增加概念数量] → 用文档说明 `start/stop` 是兼容名，`backend_open/close` 是推荐名
- [仍保留 HTTP 内部启动] → 这是当前设计现实，本轮只把它表述清楚，不强行重做
- [不扩能力面会显得 FFI 仍偏小] → 这是有意选择，符合“最小宿主面”原则

## Migration Plan

1. 编写 change 工件
2. 在头文件和实现里增加别名函数
3. 更新 README 和说明文案
4. 运行编译和 smoke，确认不破坏现有链路

## Open Questions

- 暂无。本轮先收语义，不扩 ABI 能力面。
