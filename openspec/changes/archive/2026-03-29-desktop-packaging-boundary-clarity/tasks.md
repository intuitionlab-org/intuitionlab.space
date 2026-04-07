## 1. Architecture Baseline

- [x] 1.1 更新 `ARCHITECTURE.md`，把 `desktop` 收敛为 `web` 的 Tauri 打包/容器层
- [x] 1.2 更新 `openspec/config.yaml`，反映 `desktop -> web -> api -> core` 的长期语义

## 2. Specs And Docs

- [x] 2.1 更新主 specs：`platform-delivery-architecture`、`desktop-shell-runtime`、`web-product-runtime`
- [x] 2.2 更新 `README.md`，避免继续把 `desktop` 描述成独立产品前端

## 3. Active Changes Alignment

- [x] 3.1 更新活动中的桌面相关 change artifacts，使其与新的长期语义一致
- [x] 3.2 校验 `platform-summary-runtime-hydration` 等后续 change 不再把 `desktop` 当成并列产品面
