## Purpose

定义仓库内研究执行工作台、模板和记录方式。

## Requirements

### Requirement: Repository contains an executable research workspace
系统 SHALL 在仓库中提供一套可执行的 research workspace，而不是只停留在抽象研究框架；这套工作台必须支持首轮 discovery 的样本计划、工作流重建和综合判断。

#### Scenario: Research workspace has stable structure
- **WHEN** 团队开始执行互联网暴露治理相关研究
- **THEN** 仓库中必须存在统一目录结构，用于存放假设、访谈记录、证据日志和综合结论

#### Scenario: Discovery workspace supports sampling and workflow reconstruction
- **WHEN** 团队准备启动首轮 discovery
- **THEN** 工作台必须能提供样本计划、招募检查项和工作流重建模板，而不是只提供空白访谈笔记

### Requirement: Research records use repeatable templates
系统 SHALL 为访谈记录、证据收集和综合结论提供可重复使用的模板；这些模板必须进一步细化到不同角色的访谈执行包、中文语境执行材料与 mock 示例，而不是只保留通用空白模板。

#### Scenario: New interview note follows a stable format
- **WHEN** 团队新增一条访谈记录
- **THEN** 记录必须基于统一模板填写，而不是每次自由发挥

#### Scenario: Research can start from role-specific interview packs
- **WHEN** 团队准备访谈平台、安服或业务负责角色
- **THEN** 工作台必须能提供针对该角色的专用访谈包，而不是要求研究人员自行临场改写通用提纲

#### Scenario: Research can start from localized interview packs
- **WHEN** 团队以中文语境执行首轮访谈
- **THEN** 工作台必须能提供中文版本的访谈与邀约材料，而不是要求研究者自行临场翻译

#### Scenario: Interview questions map back to hypotheses
- **WHEN** 团队准备访谈
- **THEN** 他们必须能够看到每个核心假设对应的关键问题，而不是只拿到一份线性问题清单

#### Scenario: Team can learn from a mock completed example
- **WHEN** 团队第一次使用 research workspace
- **THEN** 他们必须能看到一条完整示范样本，而不是只看到空模板

#### Scenario: Mock seeds do not contaminate real evidence
- **WHEN** 团队查看 mock 样本
- **THEN** 这些样本必须被清楚标记为内部示范，不得被误当成真实用户证据

### Requirement: Research workspace supports lightweight operational workflow
系统 SHALL 提供最小工具支持，以便团队快速创建新的研究记录；研究工作台还必须支持访谈前 briefing、访谈后分析、反证收集、样本跟踪和质量检查，而不是只提供原始模板。

#### Scenario: Team can create a new interview note quickly
- **WHEN** 团队准备记录新的访谈或发现
- **THEN** 他们必须能够通过统一脚本快速创建带日期和结构的记录文件

#### Scenario: Team aligns before first-wave interviews
- **WHEN** 团队准备开始第一轮 discovery
- **THEN** 工作台必须能提供一份 briefing，帮助团队快速统一当前问题定义、主要假设与验证重点

#### Scenario: Team can continue immediately after an interview
- **WHEN** 团队完成一轮访谈
- **THEN** 他们必须能基于现成分析清单、反证入口和记分卡立刻完成收敛动作，而不是再临时决定怎么整理

#### Scenario: First-wave notes can be prepared ahead of interviews
- **WHEN** 团队开始推进首轮 5 个样本
- **THEN** workspace 必须能提前准备好对应的记录文件和 tracker 入口，而不是等访谈结束后再创建

#### Scenario: Team checks interview-note quality consistently
- **WHEN** 团队完成一条访谈记录
- **THEN** 工作台必须能提供统一的质量检查方式，确保关键字段和结构没有缺失

### Requirement: Research evidence can roll up into a synthesis
系统 SHALL 支持将分散证据持续汇总到综合结论文档中；团队必须能够用统一记分卡持续判断哪些结论正在变强、变弱或仍待证明，且工作台必须包含基于公开资料的对照判断、差距地图和可复用案例简报。

#### Scenario: Evidence log feeds synthesis
- **WHEN** 团队积累多条访谈和对照证据
- **THEN** 工作台必须能把这些证据归并到统一 synthesis 文档，而不是只保留零散原始记录

#### Scenario: Discovery uses a repeatable scorecard
- **WHEN** 团队审视当前顶层结论是否还能继续成立
- **THEN** 他们必须能够基于统一 scorecard 记录支撑度、缺口和推翻条件，而不是只靠口头判断

#### Scenario: Comparison matrix contains an evidence-backed starting position
- **WHEN** 团队开始做公开资料或访谈前的案头研究
- **THEN** 他们必须能看到一版基于公开资料的初始比较判断，而不是从完全空白的表格开始

#### Scenario: Public evidence is packaged as reusable briefs
- **WHEN** 团队需要用公开资料解释当前产品结论
- **THEN** 工作台必须能提供结构化的 public case briefs，而不是要求团队每次重新查找和解释原始链接

#### Scenario: Gap map clarifies current-state baseline
- **WHEN** 团队进入下一阶段业务 discovery
- **THEN** 他们必须能看到当前实现已经覆盖什么、缺失什么，以及这些缺口如何映射到目标治理模型
