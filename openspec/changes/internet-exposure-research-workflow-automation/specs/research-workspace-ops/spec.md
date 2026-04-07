## MODIFIED Requirements

### Requirement: Research workspace supports lightweight operational workflow
系统 SHALL 提供最小工具支持，以便团队快速创建新的研究记录；研究工作台还必须支持样本位状态的自动更新，避免团队手工修改 markdown tracker。

#### Scenario: Team can mark an interview slot as scheduled
- **WHEN** 团队约好一场首轮访谈
- **THEN** 他们必须能通过统一脚本把对应样本位改为 `scheduled` 并写入候选人

#### Scenario: Team can mark an interview slot as completed
- **WHEN** 团队完成一场首轮访谈
- **THEN** 他们必须能通过统一脚本把对应样本位改为 `completed` 并写入候选人和 main takeaway
