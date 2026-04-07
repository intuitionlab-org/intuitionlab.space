## Why

当前 README 主推 `dx serve --package intuitionlab-ui` 作为开发入口，但实际运行会在 server build 完成后退出，导致开发代理一直返回 500。这会直接破坏日常迭代效率，也说明我们当前的 Dioxus fullstack 运行方式和官方预期存在冲突。

## What Changes

- 修复 `dx serve` 下 server 进程启动后立即退出的问题
- 去掉与 Dioxus 自带资产路由冲突的手动静态资源映射，改用官方资产入口方式
- 增加一条专门验证 `dx serve` 的脚本或检查链路，并同步更新 README

## Capabilities

### New Capabilities

- `dx-serve-workflow`: 定义 Dioxus fullstack 开发模式的正确资产接入方式和本地验证链路

### Modified Capabilities

None.

## Impact

- `crates/ui/src/app.rs`
- `crates/ui/src/server.rs`
- `README.md`
- `scripts/*`
- `openspec/changes/stabilize-dx-serve-fullstack-workflow/*`
