## Context

当前仓库虽然已经把 `desktop/` 实现为一个指向 `web/` dev/build 产物的 Tauri 工程，但长期文档仍把它描述成与 `web` 并列的正式交付面。这会制造一个持续的认知偏差：

- 文档上像是有两套产品前端边界：`web` 和 `desktop`
- 实现上其实只有一套正式前端：`web`
- `desktop` 的真实职责只是用 Tauri 承载、打包和分发 `web`

如果不把这点写死，后续 OpenSpec change 很容易继续把 `desktop` 当成独立前端来设计。

## Goals / Non-Goals

**Goals:**

- 把长期架构中的 `desktop` 收敛为 `web` 的 Tauri 打包/容器层
- 调整依赖语言，明确主链是 `desktop -> web -> api -> core`
- 让主 specs、README 和活动中的桌面相关 change 统一口径

**Non-Goals:**

- 不改变当前目录存在 `desktop/` 的事实
- 不把 Tauri 重新塞回 `web/src-tauri`
- 不修改当前桌面构建链本身；本次重点是边界语言和设计基线

## Decisions

### 1. `desktop` 继续保留独立目录，但其语义改为“Web 的桌面打包层”

保留 `desktop/` 目录是实现组织问题；它不代表 `desktop` 拥有一套独立产品边界。

这样做的原因：

- 可以保持当前 Tauri 工程和脚本组织稳定
- 同时修正文档语义，避免把目录拆分误读成业务边界拆分

### 2. 长期依赖语言改为 `desktop -> web -> api -> core`

`desktop` 不是另一个直接消费 `api` 的产品前端；它只是承载 `web`，因此其业务访问路径应通过 `web` 继承。

备选方案：

- 继续写成 `desktop -> api -> core`：会误导后续设计把 `desktop` 看成第二个并列前端

### 3. 活动中的桌面相关 change 一并校正

仅修改主 specs 不够，因为当前还有活跃 change 继续沿用旧说法。必须同步更新这些 artifacts。

## Risks / Trade-offs

- [目录和语义仍不完全同名] → 在 README 和 specs 中明确“独立目录不等于独立产品边界”
- [历史 change 会保留旧叙事] → 仅同步仍在活动区、会影响后续决策的 artifacts

## Migration Plan

1. 更新 `ARCHITECTURE.md` 与 `openspec/config.yaml`
2. 更新主 specs：`platform-delivery-architecture`、`desktop-shell-runtime`、`web-product-runtime`
3. 同步 README 与活动中的桌面相关 change
4. 将本 change 标记完成，作为新的长期基线

## Open Questions

- 当前没有开放性技术问题；关键是把语义纠正到与你刚刚明确的意图一致
