# 互联网暴露治理研究区

这个目录现在只承担一件事：

- 承接 OpenSpec 之外的概念研究与验证材料

当前最重要的不是把文档越写越多，
而是保证主线非常清楚。

## 当前正式入口

如果你现在要看当前正式概念成果，先看：

1. [`architecture/concepts/README.md`](/workspace/architecture/concepts/README.md)
2. [`architecture/concepts/graph.surql`](/workspace/architecture/concepts/graph.surql)
3. `/concepts` 页面

当前不再使用 `D2` 作为主入口。

## 当前主线

如果你要继续详细研究，再按下面顺序读：

1. `83-analysis-entry-clarification.zh.md`
2. `97-structure-grammar.zh.md`
3. `99-physical-layer-lexicon.zh.md`
4. `100-physical-layer-design-v1.zh.md`
5. `101-link-layer-design-v1.zh.md`
6. `102-network-layer-design-v1.zh.md`
7. `103-transport-layer-design-v1.zh.md`
8. `104-application-layer-design-v1.zh.md`
9. `105-business-layer-design-v1.zh.md`
10. `106-interaction-layer-design-v1.zh.md`
11. `107-scenario-layer-design-v1.zh.md`
12. `108-norm-layer-design-v1.zh.md`
13. `109-governance-layer-design-v1.zh.md`
14. `94-stix-concept-reuse.zh.md`
15. `110-web-page-structure-brief.zh.md`

这些已经足够支撑当前阶段的继续研究。

## 当前根约束

当前已经明确的结论只有这些：

- 当前研究便利入口是：`从某个终端所处位置与视角接触到的网络出口/入口开始`
- 这只是研究便利入口，不是产品概念
- 分析视角不等于被描述实体本身
- 当前唯一主描述语言是：`层 / 面 / 点 / 属性`
- 还必须分开：`领域类型 / 实例 / 属性名 / 属性值`
- 具体层点名词当前统一为：物理层 `端口`、链路层 `接口`、网络层 `节点`、传输层 `端点`、应用层 `实例`
- 业务层点当前暂采用 `业务能力`
- 交互层点当前暂采用 `交互流程`
- 场景层点当前暂采用 `场景`
- 场景层描述的不是“更大的交互流程”，而是交互流程被采用的真实情境
- 规范层点当前暂采用 `规范项`
- 治理层点当前暂采用 `治理角色`
- 在物理层、链路层、网络层、传输层、应用层、业务层、交互层、场景层、规范层与治理层里：`暴露` 都先是点属性，`暴露面` 都是由满足条件的点派生出来的子面
- 规范层回答的不是“场景为什么值得”，而是“这个场景里必须怎样、不能怎样、允许什么例外”
- 治理层回答的不是“什么值得”，而是“谁有解释权、决定权、执行授权、监督权、纠偏权”
- `TLS / DTLS / QUIC-TLS` 不单独升格成新的主层，而在传输层中以保护属性与保护面表达
- 应用层不再单独拆一个“服务层”，而是在同一层内分成 `应用协议接入面` 与 `应用资源交互面`

## 当前研究焦点

当前先不要继续扩散新的大词。

当前研究焦点是：

- 把物理层、链路层、网络层、传输层、应用层、业务层、交互层、场景层、规范层与治理层真正设计扎实
- 再决定如何往更高层扩展

## 工作流命令

1. Review the current top-level hypotheses in `00-problem-hypotheses.md`
2. Review `01-current-position-brief.md` before any first-wave interview
3. Review `83-analysis-entry-clarification.md` so the work entry is not mistaken for a product concept
4. Review `79-concept-judgement-discipline.md`, `80-endpoint-candidate-analysis.md`, and `81-endpoint-candidate-relation-kernel.md` before stabilizing any new concept language
5. Check `11-sampling-plan.md` and `12-recruiting-checklist.md` before scheduling interviews
6. Choose a target persona from `10-target-personas.md`
7. Create a new interview note:

```bash
npm run research:new:note -- <slug>
```

8. Record concrete evidence in `40-evidence-log.md`
9. Run `npm run research:check:note -- <path>` after filling a note
10. Update `45-decision-scorecard.md` and `50-synthesis.md` after every 2-3 interviews
11. Use `npm run research:status` before review meetings
12. Use `npm run research:next` to see the next suggested prepared slots
13. Use `npm run research:focus` to connect weakest conclusions to next interview choices
14. Use `npm run research:check:evidence` before changing formal evidence conclusions
15. Use `npm run research:packet [slot]` to load a minimal interview execution packet
16. Use `npm run research:brief` for a one-page Chinese field brief
17. Use `npm run research:glossary` for term and wording guardrails
18. Use `npm run research:language-map` for market language and framing-risk mapping
19. Use `npm run research:schedule -- <slot> <candidate>` to move a slot to `scheduled`
20. Use `npm run research:complete -- <slot> <candidate> <takeaway>` to move a slot to `completed`
21. Use `npm run research:report` for a current research report

## Background Material

- `101-link-layer-design-v1.zh.md`: 链路层详细设计第一版
- `102-network-layer-design-v1.zh.md`: 网络层详细设计第一版
- `103-transport-layer-design-v1.zh.md`: 传输层详细设计第一版
- `104-application-layer-design-v1.zh.md`: 应用层详细设计第一版
- `105-business-layer-design-v1.zh.md`: 业务层详细设计第一版
- `106-interaction-layer-design-v1.zh.md`: 交互层详细设计第一版
- `107-scenario-layer-design-v1.zh.md`: 场景层详细设计第一版
- `108-norm-layer-design-v1.zh.md`: 规范层详细设计第一版
- `109-governance-layer-design-v1.zh.md`: 治理层详细设计第一版
- `94-stix-concept-reuse.zh.md`: 当前保留的 STIX 基础复用建议
- `110-web-page-structure-brief.zh.md`: 当前 `web/` 页面结构简表
- `76-84`: 从研究便利入口出发、且仍保留在当前目录中的原始分析材料
- `60-66`: 外部案例与公开资料笔记
- `70-74`: 更早一轮产品与能力组织材料

## 已删除的中间稿

下面这些已被确认推翻，并已从仓库删除：

- 早期 `Entry / Target / Contact / Control / Signal / Interpretation` 概念切分
- 包含 `价值层` 的总图和层设计中间稿
- 早期 `D2` 主入口尝试
- 早期 `model.yaml` 概念主存储尝试

## Related OpenSpec Artifacts

- `openspec/specs/internet-exposure-governance/spec.md`
- `openspec/specs/internet-exposure-governance-validation/spec.md`
- `openspec/changes/archive/2026-03-29-internet-exposure-governance-mvp/`
- `openspec/changes/archive/2026-03-29-internet-exposure-governance-validation/`
