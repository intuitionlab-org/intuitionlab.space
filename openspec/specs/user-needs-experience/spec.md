## Purpose

定义正式页面如何围绕用户问题、风险和结果组织叙事，而不是只展示功能清单。

## Requirements

### Requirement: Home page explains user needs
首页 SHALL 明确表达潜在用户为何会来到这里，以及他们希望更快解决的核心问题。

#### Scenario: Home page frames visitor needs
- **WHEN** 用户访问首页
- **THEN** 页面必须展示至少一个面向用户需求或风险判断的区块，而不仅是功能和服务列表

### Requirement: Services page maps needs to outcomes
服务总览页 SHALL 把服务目录组织成从问题到结果的路径，而不是单纯的能力清单。

#### Scenario: Services page shows need-to-outcome path
- **WHEN** 用户访问 `/services`
- **THEN** 页面必须展示需求地图、价值路径或等价叙事结构

### Requirement: Service marketing pages explain problems and deliverables
服务营销页 SHALL 同时表达“用户可能遇到的问题”和“最终拿到的结果”。

#### Scenario: ACG marketing page explains problem and result
- **WHEN** 用户访问 ACG 服务页
- **THEN** 页面必须同时展示典型问题和可交付结果

#### Scenario: DDP marketing page explains problem and result
- **WHEN** 用户访问 DDP 服务页
- **THEN** 页面必须同时展示典型问题和可交付结果
