## Purpose

定义互联网暴露治理的正式概念模型、结构语法、主链层次与复用边界。

## Requirements

### Requirement: Formal concept model uses layer-face-point-attribute grammar
系统 SHALL 使用 `层 / 面 / 点 / 属性` 作为正式主描述语言，而不是继续以对象堆叠或早期候选大词作为主语言。

#### Scenario: Team defines a new concept
- **WHEN** 团队引入一个新的正式概念
- **THEN** 该概念必须先被判定为层、面、点或属性之一，并明确区分它是领域类型、实例、属性名还是属性值

### Requirement: Research entry remains a convenience entry rather than a product concept
系统 SHALL 将“某个终端所处位置与视角接触到的网络出口/入口”保留为研究便利入口，而不是把它提升为正式产品概念或主链层。

#### Scenario: Team refers to the work entry
- **WHEN** 团队使用研究入口来展开分析
- **THEN** 该入口只能作为分析起点，而不能被直接偷换成正式治理对象、正式主层或正式主实体

### Requirement: Formal main chain is defined from physical layer to governance layer
系统 SHALL 将正式主链定义为 `物理层 -> 链路层 -> 网络层 -> 传输层 -> 应用层 -> 业务层 -> 交互层 -> 场景层 -> 规范层 -> 治理层`。

#### Scenario: Team describes the formal layered chain
- **WHEN** 团队描述当前正式概念主链
- **THEN** 主链必须按上述十层表达，而不是恢复价值层、目标层或早期入口型主实体切分

### Requirement: Each formal layer uses stable point naming
系统 SHALL 为每个正式主层使用稳定、可直觉理解的点名词。

#### Scenario: Layer naming is applied consistently
- **WHEN** 团队或系统在正式材料中引用各层点实例
- **THEN** 必须分别使用 `物理端口 / 链路接口 / 网络节点 / 传输端点 / 应用实例 / 业务能力 / 交互流程 / 场景 / 规范项 / 治理角色`

### Requirement: Exposure is modeled as a point property and exposed faces are derived
系统 SHALL 将“暴露”建模为点属性，并将暴露面建模为由满足条件的点派生出来的子面，而不是把暴露面当作先验原生层对象。

#### Scenario: Team describes an exposed face
- **WHEN** 团队定义某层的暴露面
- **THEN** 该暴露面必须被解释为由 `暴露 = true` 或等价条件成立的点实例派生而来

### Requirement: Transport and application boundaries remain explicit
系统 SHALL 保持传输层与应用层边界清晰，不将 TLS 单独升格成主层，也不在应用层和传输层之间重新引入服务层。

#### Scenario: Team models protocol protection and application entry
- **WHEN** 团队定义 TLS、DTLS、QUIC-TLS、HTTP 入口、页面、API 或动作
- **THEN** TLS 类能力必须保留在传输层作为保护属性或保护面表达，而应用层必须在同一层内区分 `应用协议接入面` 与 `应用资源交互面`

### Requirement: STIX reuse is limited to stable base concepts
系统 SHALL 只复用与当前问题域不冲突的 STIX 基础概念，而不能用 STIX 的 threat-intel 对象替代正式领域概念。

#### Scenario: Team adopts a STIX concept
- **WHEN** 团队把某个 STIX 概念纳入正式模型
- **THEN** 该概念必须属于 `Identity / Relationship / Observed Data / Sighting / Note / Opinion / Report / Grouping` 这类基础复用轮子，而不能把 `Threat Actor`、`Malware`、`Indicator` 等 threat-intel 题目对象提升为当前主语言

### Requirement: Formal concept model is stored as a structured graph and exposed through a concept browser
系统 SHALL 将正式概念模型保存在结构化图存储中，并通过概念浏览页提供主链概览、目录浏览与关系探索，而不是继续把中间概念设计分散在多个并列主存储里。

#### Scenario: Team inspects the current formal concept model
- **WHEN** 团队查看当前正式概念模型
- **THEN** 应存在单一结构化图存储作为正式来源，并能通过概念浏览页查看主链、局部关系、实例链和细粒度概念目录
