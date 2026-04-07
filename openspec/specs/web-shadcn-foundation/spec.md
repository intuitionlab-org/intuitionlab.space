## Purpose

定义 `web/` 中可被正式页面共享消费的 shadcn 基础组件层。

## Requirements

### Requirement: Web includes a real shadcn foundation layer
系统 SHALL 在 `web/` 中提供真实可用的 shadcn 基础层，而不是只在文档中声明 `shadcn`。

#### Scenario: Shadcn foundation files are present
- **WHEN** 开发者检查 `web/` 工程
- **THEN** 必须能看到 `components.json`、`cn` 工具函数和标准 shadcn 风格的基础 UI 组件

### Requirement: Shared pages consume the shadcn foundation
系统 SHALL 让正式 Web 的共享页面或共享组件真实消费 shadcn 基础组件，而不是继续全部停留在手写 Tailwind primitive。

#### Scenario: Shared UI uses shadcn components
- **WHEN** 开发者检查首页或共享展示组件
- **THEN** 必须能看到这些页面通过 shadcn 风格的 `button / card / badge / alert` 等基础组件渲染

### Requirement: Shadcn adoption stays aligned with the existing visual language
系统 SHALL 在引入 shadcn 基础层时保持当前正式 Web 的视觉语言，而不是把页面重置为模板化默认样式。

#### Scenario: Existing theme is preserved
- **WHEN** shadcn 基础组件被接入现有页面
- **THEN** 组件必须沿用当前项目的配色、圆角和排版方向，而不是退回默认主题
