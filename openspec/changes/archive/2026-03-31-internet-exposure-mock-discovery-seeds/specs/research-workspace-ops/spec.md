## MODIFIED Requirements

### Requirement: Research records use repeatable templates
系统 SHALL 为访谈记录、证据收集和综合结论提供可重复使用的模板；research workspace 还应包含明确标注的 mock 样本，用于示范一条访谈如何完整回流到证据和综合结论。

#### Scenario: Team can learn from a mock completed example
- **WHEN** 团队第一次使用 research workspace
- **THEN** 他们必须能看到一条完整示范样本，而不是只看到空模板

#### Scenario: Mock seeds do not contaminate real evidence
- **WHEN** 团队查看 mock 样本
- **THEN** 这些样本必须被清楚标记为内部示范，不得被误当成真实用户证据
