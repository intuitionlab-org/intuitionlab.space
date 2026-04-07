## Purpose

定义 UI 页面渲染层与支撑逻辑的模块边界。

## Requirements

### Requirement: UI page support logic is separated from page rendering
较复杂的 UI 页面 SHALL 将支撑逻辑从页面渲染主体中拆出，而不是长期堆叠在单一页面文件里。

#### Scenario: Console page uses support module
- **WHEN** 开发者查看平台控制台页
- **THEN** 页面中的 copy 与数据塑形逻辑必须位于独立 support 模块

#### Scenario: ACG system pages use support helpers
- **WHEN** 开发者查看 ACG system 页面
- **THEN** 页面中的 grouping/reset 等辅助逻辑必须位于独立 support 模块

### Requirement: Page entrypoints remain stable after slicing
页面切片后，现有页面入口函数与路由 SHALL 保持稳定。

#### Scenario: Existing routes still render same page entrypoints
- **WHEN** 路由系统加载现有页面
- **THEN** 页面入口函数和路由行为不应因为切片而改变
