## ADDED Requirements

### Requirement: Home page acts as the formal product entry surface
首页 SHALL 作为正式产品入口面，先表达产品主语、核心问题和进入路径，而不是继续以运行态摘要卡片作为主结构。

#### Scenario: Home page opens with a product-level hero
- **WHEN** 用户访问 `/`
- **THEN** 页面必须先展示产品主语、核心问题表达和至少两个明确入口动作，而不是先展示统计卡片

### Requirement: Home page organizes services as outcome lanes
首页 SHALL 以服务车道或等价结构组织 ACG、DDP 和 Insights，使用户能够理解每个服务解决的问题与进入路径。

#### Scenario: Service lanes connect problem to entry
- **WHEN** 用户浏览首页中的服务区
- **THEN** 每个服务条目必须同时表达它解决的问题、带来的结果和进入服务页或控制台的入口

### Requirement: Home page preserves console continuity without becoming a dashboard
首页 SHALL 保留进入控制台的连续性，但不得退化成控制台摘要页。

#### Scenario: Home page exposes console continuity
- **WHEN** 用户访问首页
- **THEN** 页面必须提供清晰的控制台续接入口，同时首页主结构仍然必须以产品入口叙事为主
