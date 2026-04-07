## Purpose

定义站点样式入口、分层目录和 utility 收敛规则。

## Requirements

### Requirement: Site stylesheet uses a layered entrypoint
站点 SHALL 保留单一公共样式入口，并通过该入口显式声明和导入分层样式文件。

#### Scenario: Site CSS acts as manifest
- **WHEN** 浏览器请求 `/assets/site.css`
- **THEN** 该文件必须作为样式入口清单存在，并显式导入分层样式资源

### Requirement: Styles are organized by responsibility
样式系统 SHALL 按 foundation、layout、components、features 四类职责组织文件，避免所有规则继续混在单文件中。

#### Scenario: Foundation holds tokens and utilities
- **WHEN** 开发者查找变量、基础规则或 utility
- **THEN** 应能在 `foundation/` 中找到对应定义

#### Scenario: Feature styles stay out of foundation
- **WHEN** 开发者查找平台页或服务工作台样式
- **THEN** 应能在 `features/` 中找到对应定义，而不是混在 foundation 中

### Requirement: Used utility classes are explicitly defined
对于页面中继续使用的 utility 类，样式系统 SHALL 显式提供定义，避免出现“类名存在但样式未生效”的情况。

#### Scenario: Utility used in templates is backed by CSS
- **WHEN** 页面模板使用 utility 类
- **THEN** 样式系统必须存在对应规则，或模板应改用语义类
