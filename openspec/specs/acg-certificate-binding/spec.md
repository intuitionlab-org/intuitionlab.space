## Purpose

定义 ACG MVP 阶段的最小证书绑定语义，确保 production 外部入口在进入 Ready 前具备基本可交付性。

## Requirements

### Requirement: ACG entry can reference a certificate
ACG 的入口对象 SHALL 能够记录证书引用。

#### Scenario: Entry records certificate reference
- **WHEN** 用户为 ACG 入口配置证书
- **THEN** 系统必须能记录该证书引用

### Requirement: Production external ready entries require certificate
ACG 的 production 外部入口在进入 Ready 时 SHALL 具备证书引用。

#### Scenario: Ready production host without certificate is rejected
- **WHEN** 用户尝试将 production 环境的外部主机入口标记为 Ready
- **THEN** 如果没有证书引用，系统必须拒绝该状态流转

### Requirement: Console exposes certificate reference
ACG 控制台 SHALL 在表单和卡片中显式展示证书引用。

#### Scenario: Form captures certificate reference
- **WHEN** 用户访问 ACG 配置页
- **THEN** 表单必须提供证书引用输入项
