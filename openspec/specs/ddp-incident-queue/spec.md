## Purpose

定义 DDP MVP 阶段的最小处置对象、状态与事件关联规则。

## Requirements

### Requirement: DDP incident queue references existing events
DDP 的处置对象 SHALL 引用已存在事件，而不是独立漂浮。

#### Scenario: Incident references an existing event
- **WHEN** 用户创建一条处置记录
- **THEN** 系统必须要求其关联到已存在事件

### Requirement: Incident has processing state and verdict
DDP 的处置对象 SHALL 至少包含处理状态和处置结论。

#### Scenario: Incident captures processing semantics
- **WHEN** 用户记录一条事件处置项
- **THEN** 系统必须允许记录其处理状态和结论

### Requirement: Console exposes incident queue page
DDP 控制台 SHALL 提供独立的处置队列页。

#### Scenario: DDP has queue page
- **WHEN** 用户访问 DDP 控制台
- **THEN** 系统必须存在处置队列页，而不是只停留在事件页
