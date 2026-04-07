## ADDED Requirements

### Requirement: Repository contains an executable research workspace
系统 SHALL 在仓库中提供一套可执行的 research workspace，而不是只停留在抽象研究框架。

#### Scenario: Research workspace has stable structure
- **WHEN** 团队开始执行互联网暴露治理相关研究
- **THEN** 仓库中必须存在统一目录结构，用于存放假设、访谈记录、证据日志和综合结论

### Requirement: Research records use repeatable templates
系统 SHALL 为访谈记录、证据收集和综合结论提供可重复使用的模板。

#### Scenario: New interview note follows a stable format
- **WHEN** 团队新增一条访谈记录
- **THEN** 记录必须基于统一模板填写，而不是每次自由发挥

### Requirement: Research workspace supports lightweight operational workflow
系统 SHALL 提供最小工具支持，以便团队快速创建新的研究记录。

#### Scenario: Team can create a new interview note quickly
- **WHEN** 团队准备记录新的访谈或发现
- **THEN** 他们必须能够通过统一脚本快速创建带日期和结构的记录文件

### Requirement: Research evidence can roll up into a synthesis
系统 SHALL 支持将分散证据持续汇总到综合结论文档中。

#### Scenario: Evidence log feeds synthesis
- **WHEN** 团队积累多条访谈和对照证据
- **THEN** 工作台必须能把这些证据归并到统一 synthesis 文档，而不是只保留零散原始记录
