## MODIFIED Requirements

### Requirement: Repository contains an executable research workspace
系统 SHALL 在仓库中提供一套可执行的 research workspace，而不是只停留在抽象研究框架；这套工作台必须支持首轮 discovery 的样本计划、工作流重建和综合判断。

#### Scenario: Research workspace has stable structure
- **WHEN** 团队开始执行互联网暴露治理相关研究
- **THEN** 仓库中必须存在统一目录结构，用于存放假设、访谈记录、证据日志和综合结论

#### Scenario: Discovery workspace supports sampling and workflow reconstruction
- **WHEN** 团队准备启动首轮 discovery
- **THEN** 工作台必须能提供样本计划、招募检查项和工作流重建模板，而不是只提供空白访谈笔记

### Requirement: Research evidence can roll up into a synthesis
系统 SHALL 支持将分散证据持续汇总到综合结论文档中；团队必须能够用统一记分卡持续判断哪些结论正在变强、变弱或仍待证明。

#### Scenario: Evidence log feeds synthesis
- **WHEN** 团队积累多条访谈和对照证据
- **THEN** 工作台必须能把这些证据归并到统一 synthesis 文档，而不是只保留零散原始记录

#### Scenario: Discovery uses a repeatable scorecard
- **WHEN** 团队审视当前顶层结论是否还能继续成立
- **THEN** 他们必须能够基于统一 scorecard 记录支撑度、缺口和推翻条件，而不是只靠口头判断
