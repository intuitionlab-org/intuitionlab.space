# 当前页面结构简表

这份文档只做一件事：

- 用简要页面结构的形式，留存当前 `web/` 的页面设计

它不是详细原型说明，
也不是完整 IA 设计稿。

它只回答：

- 当前有哪些正式页面
- 每个页面承担什么任务
- 它们之间如何续接

## 1. 总体原则

当前页面结构分为两层：

- `site`
- `services / app shell`

其中：

- `site` 负责入口、解释、理解、续接
- `services` 负责能力选择、工作台进入、页内工作面切换

## 2. 顶层页面树

```text
/
├── Home
├── Services
├── Insights
├── Concepts
└── Console
```

### Home `/`

作用：

- 解释产品是什么
- 回答为什么需要它
- 提供进入服务页、控制台、概念页的入口

结构：

- Hero
- Proof / summary strip
- Product lanes
- Operating logic
- Continuity / entry actions

### Services `/services`

作用：

- 作为能力导向的正式 app shell
- 让用户选择当前要进入哪类工作台

结构：

- `AppHeader`
- `Sidebar`
- `SidebarDrawer`
- `Content`

### Insights `/insights`

作用：

- 承载分析性、解释性、证据阅读型内容

### Concepts `/concepts`

作用：

- 承载概念图、概念邻域、概念目录等结构认知内容

### Console `/console`

作用：

- 提供轻量运行态视图和当前状态入口

## 3. Services 页内结构

`/services` 当前不是简单目录页，
而是单页应用式能力壳层。

页面骨架：

```text
AppShell
├── AppHeader
├── Sidebar
│   └── SidebarDrawer
└── Content
    ├── PageHeader
    └── PageBody
```

### Sidebar 一级能力

```text
Home
Overview
Policies
Events
Logs
Knowledge
Settings
```

说明：

- `Home` 是 app 内部起点
- `Overview` 是一级直达页
- 其他一级能力通过 `SidebarDrawer` 展开二级页面入口

### SidebarDrawer 二级页

二级页按能力分组，不再按底层产品模块分组。

例如：

- `Policies`
  - Exposure policies
  - Access policies
  - Response policies
  - Template library
  - Drafts
  - Reviews
  - Publish history
  - Rollback history
  - Effective state

- `Events`
  - Current state
  - Live feed
  - Priority queue
  - Triage

- `Logs`
  - Audit
  - Other log-reading surfaces

- `Knowledge`
  - Concept model
  - Playbooks

- `Settings`
  - Node settings
  - Runtime parameters

## 4. 页面类型

当前二级页并不都是同一种页面，
而是带有明确的页面语义。

### 页面大类

- `overview`
- `operations`
- `knowledge`
- `settings`

### 工作面类型

- `entry`
- `list`
- `queue`
- `history`
- `workflow`
- `detail`
- `reference`
- `form`

这意味着：

- `Policies` 下的页面更偏控制与治理工作面
- `Events / Logs` 下的页面更偏事件、队列、时间线与证据
- `Knowledge` 下的页面更偏说明、概念、参考
- `Settings` 下的页面更偏配置与参数输入

## 5. 当前续接逻辑

当前稳定续接关系是：

```text
Home
  -> Services
  -> Concepts
  -> Console

Services
  -> capability drawer
  -> section page

Console
  -> current state
  -> service-specific view
```

用一句话概括：

- `Home` 负责“解释和引导进入”
- `Services` 负责“选择能力并进入工作台”
- `Insights` 负责“解释证据和分析结果”
- `Concepts` 负责“理解概念结构”
- `Console` 负责“看当前状态并快速续接”

## 6. 当前页面设计的最小结论

当前正式页面设计已经固定为：

- 顶层按用户任务分，不按底层技术模块分
- 服务页按能力分，不按产品线分
- 工作台页按页面类型区分，而不是全部套同一模板
- 官网入口与系统壳层是两种不同任务，不强行合并
