## MODIFIED Requirements

### Requirement: Research workspace supports lightweight operational workflow
系统 SHALL 提供最小工具支持，以便团队快速创建新的研究记录；研究工作台还必须能把当前最弱结论与下一步建议访谈槽位联系起来，并能检查正式 evidence log 是否被 mock 内容污染。

#### Scenario: Team can focus on the weakest current conclusions
- **WHEN** 团队决定下一步访谈重点
- **THEN** 他们必须能通过统一入口看到当前最低分结论和最匹配的 prepared 访谈槽位

#### Scenario: Team can detect evidence contamination early
- **WHEN** 团队维护正式 evidence log
- **THEN** 工作台必须能检查其中是否误引用 mock 示例或其他非真实证据
