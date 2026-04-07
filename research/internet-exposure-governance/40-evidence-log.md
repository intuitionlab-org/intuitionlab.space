# Evidence Log

Record only concrete evidence here.
Do not mix in broad interpretation unless it is directly tied to evidence.

| Date | Source type | Source | Evidence | Supports | Weakens |
| --- | --- | --- | --- | --- | --- |
| YYYY-MM-DD | interview / public doc / current workflow |  |  |  |  |
| 2026-03-31 | public research | Gartner CTEM 2024 trends press release | Gartner publicly frames CTEM as continual evaluation of accessibility, exposure and exploitability, aligned to threat vectors or business projects | Top-level frame is broader than gateway config; lifecycle governance | Narrow “gateway-only” framing |
| 2026-03-31 | public research | Gartner EASM market description | Gartner publicly describes EASM as discovery of internet-facing enterprise assets, systems and exposures exploitable by attackers | Internet-facing exposure is a real problem domain; exposure includes multiple object types | Purely internal or gateway-only framing |
| 2026-03-31 | public research | Gartner ASM guidance summary | Gartner publicly notes CMDBs lack security and data context and that disparate inventory sources do not provide a unified view | Fragmentation thesis; need for coherent governance object | Assumption that existing inventory systems are already enough |
| 2026-03-31 | public research | Microsoft EASM discovery docs | Microsoft publicly lists domains, IP blocks, hosts, pages and SSL certificates as internet-exposed discovery objects | Multi-object exposure domain; fragmentation thesis | A single gateway-only object model |
| 2026-03-31 | public research | Kong routes/services docs and Azure Application Gateway docs | Official gateway/control-plane docs center routes, services, listeners and URL routing as first-order control objects | Entry-type entities as strong MVP primary object candidates | A purely capability-level first object model |
| 2026-03-31 | public research | MITRE Engage handbook | Public deception guidance frames deception as a planning-and-learning method rather than only a point tool | Deception as method family | Deception as top-level product frame by default |
| 2026-03-31 | public research | Higress official docs | Official Higress docs reinforce gateway control, routing and policy governance as a concrete operational language in Chinese platform contexts | Entry-type entities; access control as a method family | Claim that the product must be framed only in abstract governance language |
| 2026-03-31 | public research | Tencent Cloud ACDP product docs | Tencent publicly frames deception around warning, response and attack behavior analysis rather than generic gateway control | Deception as a method family; feedback-oriented role of deception | Treating deception as the sole top-level frame |

## Evidence Categories

- Product frame
- Governance object
- Core scenario
- MVP primary entity
- Buying center
- Tool fragmentation
- Retirement pain
