## Purpose

定义 ACG 配置对象在 MVP 阶段的最小编辑语义与控制台交互。

## Requirements

### Requirement: ACG config can be updated without recreating the object
ACG 配置对象 SHALL 支持在保持对象身份稳定的前提下被更新，而不是只能删除重建。

#### Scenario: Existing config is updated in place
- **WHEN** 用户编辑一条已有 ACG 配置并提交
- **THEN** 系统必须更新该对象，而不是创建一个新的对象

### Requirement: Editing preserves stable config identity
ACG 配置的 MVP 编辑流程 SHALL 保持稳定身份，不在本轮开放 `slug` 重命名。

#### Scenario: Slug remains read-only during editing
- **WHEN** 用户进入 ACG 配置编辑模式
- **THEN** 系统必须保留原有 `slug` 作为稳定标识，而不是允许其被修改

### Requirement: Updated config reuses existing validation semantics
ACG 配置在更新时 SHALL 复用现有 host 唯一性与 Ready 校验规则。

#### Scenario: Duplicate host update is rejected
- **WHEN** 用户把一条配置更新为与同环境其他配置重复的 host
- **THEN** 系统必须拒绝该更新

#### Scenario: Ready config update still requires certificate
- **WHEN** 一条 `Ready` 的 production 外部入口被更新为缺少证书引用
- **THEN** 系统必须拒绝该更新

### Requirement: Console provides an explicit edit mode
ACG 控制台 SHALL 提供显式编辑模式，用于把已有对象加载回表单并保存或取消。

#### Scenario: Card enters edit mode
- **WHEN** 用户在 ACG 配置卡片上点击编辑动作
- **THEN** 系统必须把该对象加载到编辑表单中

#### Scenario: Edit mode can be cancelled
- **WHEN** 用户取消当前编辑
- **THEN** 表单必须退出编辑模式并恢复到创建模式
