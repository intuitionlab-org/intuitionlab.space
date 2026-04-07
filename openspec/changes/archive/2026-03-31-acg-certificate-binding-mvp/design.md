## Context

ACG 已经开始表达入口主机和发布状态，但对 production 外部入口来说，仅有主机还不够。  
在真实接入治理场景里，主机和证书至少需要形成一个最小绑定语义，否则控制面很难回答“这条入口是否真的可交付”。

## Goals / Non-Goals

**Goals:**

- 增加 `certificate_ref` 字段
- 对 production 外部入口增加最小证书引用规则
- 保持实现轻量，不引入完整证书对象

**Non-Goals:**

- 不实现证书管理系统
- 不做通配符证书复杂匹配
- 不引入多证书绑定

## Decisions

### 1. MVP 先使用字符串引用

证书引用先建模为简单字符串 `certificate_ref`，表示真实证书管理系统中的稳定标识。

### 2. Ready 校验只约束 production 外部入口

规则：

- `environment == production`
- 且 `host` 不以 `.internal` 结尾
- 则 `Ready` 需要非空 `certificate_ref`

### 3. 非 production 或 internal host 不强制证书

这样可以兼容内网、测试和尚未完成证书接入的阶段，不会让 MVP 过重。

## Risks / Trade-offs

- [规则过轻] → 本轮只解决“最小可交付性”，不模拟真实证书生命周期
- [internal 判定较粗] → 先以 `.internal` 作为简单规则，后续可扩展
- [字符串引用过薄] → 对 MVP 足够，后续再升级为证书对象

## Migration Plan

1. 固化工件
2. 在 `core` 中增加 `certificate_ref`
3. 在 `api/ui` 中同步字段和校验反馈
4. 运行编译和 smoke

## Open Questions

- 后续是否引入 `tls_mode`
