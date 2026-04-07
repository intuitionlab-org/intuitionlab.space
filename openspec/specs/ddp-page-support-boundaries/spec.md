## Purpose

定义 DDP system 页面渲染层与支撑逻辑的模块边界。

## Requirements

### Requirement: DDP system page support logic is separated from rendering
DDP 的 system 页面 SHALL 将 grouping 与页面辅助逻辑从页面渲染主体中拆出，而不是长期堆叠在单一页面文件里。

#### Scenario: Resource page uses support module
- **WHEN** 开发者查看 DDP 资源页
- **THEN** 资源分组与表单辅助逻辑必须位于独立 support 模块

#### Scenario: Event and incident pages use support module
- **WHEN** 开发者查看 DDP 事件页或处置页
- **THEN** 分组与表单辅助逻辑必须位于独立 support 模块

### Requirement: DDP page entrypoints remain stable after slicing
DDP 页面切片后，现有页面入口函数与路由 SHALL 保持稳定。

#### Scenario: Existing DDP routes still render same entrypoints
- **WHEN** 路由系统加载现有 DDP 页面
- **THEN** 页面入口函数和路由行为不应因为切片而改变
