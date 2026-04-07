## ADDED Requirements

### Requirement: Product is defined as internet exposure governance
系统 SHALL 将顶层产品主语定义为“互联网暴露治理”，而不是继续以单一技术模块或单一安全方法描述自身。

#### Scenario: Product definition is centered on governance
- **WHEN** 团队描述产品顶层定位
- **THEN** 产品必须被表述为对企业互联网暴露进行持续治理，而不是表述为单一网关产品或单一欺骗产品

### Requirement: Governance object is an outward exposure entity
系统 SHALL 将“对外暴露实体”定义为核心治理对象。

#### Scenario: Exposure entity has a minimum identity
- **WHEN** 团队定义一个被治理对象
- **THEN** 该对象必须至少能回答为什么暴露、从哪里暴露、暴露了什么、谁负责、现在是否合理

### Requirement: Core scenario is lifecycle governance of an exposure entity
系统 SHALL 将“对外暴露实体生命周期治理”定义为核心场景。

#### Scenario: Core scenario covers full lifecycle
- **WHEN** 团队描述第一优先场景
- **THEN** 场景必须覆盖提出需求、定义实体、校验、暴露、观察、反馈、收敛和回收，而不是只覆盖配置创建

### Requirement: MVP is centered on entry-type exposure entities
系统 SHALL 将入口型对外暴露实体定义为 MVP 的第一主实体。

#### Scenario: MVP does not over-expand object types
- **WHEN** 团队定义第一阶段 MVP
- **THEN** MVP 必须优先治理入口型对外暴露实体，而不是试图同时把所有数据对象、反馈对象和附属对象都提升为主实体

### Requirement: MVP proves a minimum governance loop
系统 SHALL 将“登记、校验、观察、收敛、回收”定义为第一阶段最小成立闭环。

#### Scenario: MVP is judged by governance closure
- **WHEN** 团队评估第一阶段是否成立
- **THEN** 判断标准必须是一个入口型对外暴露实体能否被完整治理，而不是页面数量或模块数量
