## Purpose

定义产品顶层主语、治理对象、核心场景与 MVP 边界。

## Requirements

### Requirement: Product is defined as internet exposure governance
系统 SHALL 将顶层产品主语定义为“互联网暴露治理”，而不是继续以单一技术模块或单一安全方法描述自身。

#### Scenario: Product definition is centered on governance
- **WHEN** 团队描述产品顶层定位
- **THEN** 产品必须被表述为对企业互联网暴露进行持续治理，而不是表述为单一网关产品或单一欺骗产品

### Requirement: Governance object is an outward exposure structure
系统 SHALL 将“对外暴露”定义为跨层、可描述、可观察、可约束、可治理的结构化对象，而不是把治理对象压缩成单一入口对象或单一配置对象。

#### Scenario: Governance object carries layered minimum description
- **WHEN** 团队定义一个被治理对象
- **THEN** 该对象必须至少能回答从哪些层和点暴露、暴露了什么、处于什么业务与场景中、受什么规范约束、由谁承担治理责任

### Requirement: Core scenario is lifecycle governance of an exposure entity
系统 SHALL 将“对外暴露实体生命周期治理”定义为核心场景。

#### Scenario: Core scenario covers full lifecycle
- **WHEN** 团队描述第一优先场景
- **THEN** 场景必须覆盖提出需求、定义实体、校验、暴露、观察、反馈、收敛和回收，而不是只覆盖配置创建

### Requirement: Formal concept model is layered rather than entry-object centered
系统 SHALL 将正式概念模型建立在跨层主链之上，而不是继续把入口型对象提升为当前概念设计的唯一中心。

#### Scenario: Research entry does not become the formal model center
- **WHEN** 团队同步当前正式概念设计
- **THEN** 研究入口只能作为分析便利入口保留，而正式模型必须以物理层到治理层的主链表达对外暴露

### Requirement: MVP proves a minimum governance loop
系统 SHALL 将“登记、校验、观察、收敛、回收”定义为第一阶段最小成立闭环。

#### Scenario: MVP is judged by governance closure
- **WHEN** 团队评估第一阶段是否成立
- **THEN** 判断标准必须是一个入口型对外暴露实体能否被完整治理，而不是页面数量或模块数量
