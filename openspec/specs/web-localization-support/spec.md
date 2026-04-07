## Purpose

定义正式 `web/` 前端的中英双语支持与运行期语言切换能力。

## Requirements

### Requirement: Formal web frontend supports English and Chinese
系统 SHALL 为正式 `web/` 前端提供中英双语文案支持，而不是只提供英文界面。

#### Scenario: Locale provider exposes bilingual copy
- **WHEN** 正式前端加载共享文案
- **THEN** 系统必须能在英语和中文之间切换共享页面文案，而不是只存在单语字符串

### Requirement: Users can switch locale at runtime
系统 SHALL 允许用户在前端运行期切换当前语言，而不依赖重新构建前端。

#### Scenario: Locale switch updates shared UI
- **WHEN** 用户切换语言
- **THEN** 导航、banner、首页、服务页、控制台页和洞察页必须切换到对应语言文案

### Requirement: Localization does not break static export
系统 SHALL 在支持双语文案的同时保持 `build:web` 与 `build:web:desktop` 可用。

#### Scenario: Static export still succeeds with bilingual UI
- **WHEN** 仓库执行正式 Web 构建或 desktop 静态导出
- **THEN** 构建必须继续通过，而不是因为 locale 实现破坏静态导出
