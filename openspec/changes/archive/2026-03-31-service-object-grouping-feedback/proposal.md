## Why

ACG 配置页和 DDP 资源页已经具备模板与 workspace，但对象列表仍然是平铺的，操作反馈也比较薄。随着对象数量增加，用户需要更容易看出它们是如何按上游、协议或路径策略组织起来的，同时在创建/删除之后获得更明确的页面级反馈。

## What Changes

- 为 ACG 配置页增加按路径策略分组的对象视图和更可扫描的配置卡片
- 为 DDP 资源页增加按协议分组的对象视图和更可扫描的资源卡片
- 引入统一的页面级操作反馈条，用于表达创建/删除结果和当前状态

## Capabilities

### New Capabilities

- `service-object-grouping`: 定义服务对象列表的分组展示、卡片信息密度和操作反馈要求

### Modified Capabilities

None.

## Impact

- `crates/ui/src/components/*`
- `crates/ui/src/features/acg/shared/*`
- `crates/ui/src/features/ddp/shared/*`
- `crates/ui/src/features/acg/system/*`
- `crates/ui/src/features/ddp/system/*`
- `crates/ui/assets/site.css`
- `openspec/changes/service-object-grouping-feedback/*`
