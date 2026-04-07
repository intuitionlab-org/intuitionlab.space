## Why

当前 FFI 公开面和它对外呈现的概念还不够一致：头文件强调“同一 handle 同时带出 FFI / REST / server function”，但函数命名仍以 `start/stop` 为中心，容易把宿主层理解成“启动 HTTP 服务的包装”，而不是“拿到一个 backend context 的宿主入口”。

## What Changes

- 在不破坏现有 ABI 的前提下，引入更清晰的 backend-handle 命名别名
- 更新头文件、README 和设计说明，让 `ffi` 的最小公开面与宿主层定位一致
- 明确当前 FFI 仍然是最小公开面，而不是镜像整个 `api`

## Capabilities

### New Capabilities

- `ffi-host-boundary`: 定义 FFI 作为宿主层入口的公开语义、命名和最小能力面

### Modified Capabilities

None.

## Impact

- `crates/ffi/intuitionlab.h`
- `crates/ffi/src/lib.rs`
- `README.md`
- `openspec/changes/ffi-host-boundary-clarity/*`
