# Design: multi-service-console-platform

## 1. 设计决议

本 change 确立以下决议：

1. `services/*` 是服务 marketing 表面
2. `console/*` 是控制台平台与服务 system 表面
3. 每个服务 feature 统一采用 `marketing / system / shared`
4. 控制台平台首页不是某个服务的首页，而是服务系统聚合入口
5. 服务元数据由统一目录提供，避免多页重复维护

## 2. 路由结构

推荐结构：

```text
/services
/services/<service>

/console
/console/<service>
/console/<service>/<section>
```

当前已落地示例：

- `/services/acg`
- `/services/ddp`
- `/console`
- `/console/acg`
- `/console/acg/configs`
- `/console/ddp`
- `/console/ddp/resources`

## 3. feature 结构

每个服务 feature 应组织为：

```text
features/<service>/
  marketing/
  system/
  shared/
```

含义：

- `marketing`：对外服务介绍页
- `system`：服务控制台子系统
- `shared`：marketing 与 system 共享的块

## 4. 服务目录

引入统一的 `service_catalog`：

- 作为服务身份与状态的单一来源
- 用于首页服务卡片
- 用于服务目录页
- 用于控制台平台首页

服务目录应至少包含：

- `id`
- `title`
- `status`
- `status_tone`
- `home_desc`
- `services_desc`
- `console_desc`
- `marketing_route`
- `console_route`

## 5. 控制台壳层

引入平台级控制台壳层组件，用于统一：

- 服务身份
- 状态徽标
- marketing 返回入口
- 页签导航
- 标题与摘要

这类壳层组件应服务于多个服务，而不是只服务某一个服务。

## 6. 当前实现映射

当前代码已落地以下模式：

- `acg`
  - 有真实管理链路
  - `system` 已具备多页结构
- `ddp`
  - 已具备 marketing + system + 真实资源配置链路
  - 已具备总览页与资源页两条控制台页面

正式命名与规范内部标识：

- `acg` -> `应用控制网关`
- `ddp` -> `欺骗防御平台`

## 7. 后续建议

后续新增服务时，优先沿以下顺序：

1. 在 `service_catalog` 注册服务
2. 建立 `features/<service>/marketing`
3. 建立 `features/<service>/system`
4. 根据需要增加 `shared`
5. 在 `pages/` 只保留最薄入口

当前平台还可继续提升的方向：

1. 让各服务的 system 页面继续扩展为更完整的多页子系统
2. 为控制台平台页增加更丰富的跨服务摘要与最近活动
3. 持续把页面表面与命名体系收敛到统一产品语言
