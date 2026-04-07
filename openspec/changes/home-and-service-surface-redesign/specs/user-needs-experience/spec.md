## MODIFIED Requirements

### Requirement: Home page explains user needs
首页 SHALL 明确表达潜在用户为何会来到这里，以及他们希望更快解决的核心问题。

#### Scenario: Home page frames visitor needs
- **WHEN** 用户访问首页
- **THEN** 页面必须展示至少一个面向用户需求或风险判断的区块，而不仅是功能和服务列表

#### Scenario: Home page connects need to service entry
- **WHEN** 用户浏览首页中的服务结构
- **THEN** 页面必须能把用户问题、服务结果和下一步入口连成清晰路径，而不是把三类服务平铺成普通卡片集合

### Requirement: Services page maps capabilities to user outcomes
服务总览页 SHALL 把能力目录组织成从问题到结果的路径，而不是单纯的产品或服务清单。

#### Scenario: Services page shows need-to-outcome path
- **WHEN** 用户访问 `/services`
- **THEN** 页面必须展示需求地图、价值路径或等价叙事结构

#### Scenario: Services page keeps outcome path inside a capability shell
- **WHEN** 用户在 `/services` 中切换不同能力与子菜单
- **THEN** 页面必须保持统一能力壳层，并在页内展示该能力解决的问题、带来的结果和可进入的工作台路径
