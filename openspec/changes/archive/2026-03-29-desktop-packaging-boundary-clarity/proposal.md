## Why

当前仓库把 `desktop` 描述成与 `web` 并列的正式交付面，但实际意图并不是“第二套前端边界”，而是“用 Tauri 把正式 Web 前端打包到桌面”。如果继续把 `desktop` 说成独立产品面，后续文档和实现会误导出两套消费边界、两套前端职责和错误的依赖方向。

## What Changes

- **BREAKING** 将长期架构中的 `desktop` 从“独立正式交付面”收敛为“对 `web` 的 Tauri 打包/容器层”
- 调整长期依赖图，明确 `desktop -> web -> api -> core`，而不是 `desktop -> api -> core`
- 更新与桌面相关的主规格、README 和活动 change，使其与“desktop 是 web 的打包层”保持一致

## Capabilities

### New Capabilities
None.

### Modified Capabilities
- `platform-delivery-architecture`: 收敛 `desktop` 的长期角色为 Web 的桌面打包层
- `desktop-shell-runtime`: 调整桌面 runtime 的 requirement，强调其主要职责是承载和打包 `web`
- `web-product-runtime`: 明确桌面复用的是 `web` 本身，而不是另一个并列产品面

## Impact

- `ARCHITECTURE.md`
- `openspec/config.yaml`
- `openspec/specs/platform-delivery-architecture/spec.md`
- `openspec/specs/desktop-shell-runtime/spec.md`
- `openspec/specs/web-product-runtime/spec.md`
- `README.md`
- 活动中的桌面相关 change artifacts
