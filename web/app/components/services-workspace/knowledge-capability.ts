import type { Locale } from "@lib/i18n";
import type { CapabilityDefinition } from "./types";

export function createKnowledgeCapability(locale: Locale): Omit<CapabilityDefinition, "id" | "icon"> {
  if (locale === "zh") {
    return {
      label: "知识",
      subtitle: "沉淀说明与经验",
      description: "知识区让平台不只是原始操作面，还能沉淀可复用的解释与经验。",
      groups: [
        {
          title: "说明区",
          clusters: [
            {
              title: "模型与手册",
              items: [
                { id: "capability-model", title: "能力模型", summary: "解释能力、子区和系统面的关系。", pageType: "knowledge", workSurfaceType: "reference", bullets: ["概念解释", "面向操作员的命名", "为什么这样组织"], primaryHref: "/concepts", primaryLabel: "打开概念图" },
                { id: "playbooks", title: "操作手册", summary: "可复用的处理与响应模式。", pageType: "knowledge", workSurfaceType: "reference", bullets: ["推荐第一步", "决策支持", "预期产出"] }
              ]
            },
            {
              title: "案例材料",
              items: [
                { id: "case-briefs", title: "案例摘要", summary: "对重复出现情况的简要总结。", pageType: "knowledge", workSurfaceType: "reference", bullets: ["触发模式", "采取动作", "有效结果"] }
              ]
            }
          ]
        },
        {
          title: "可复用认知",
          clusters: [
            {
              title: "共享术语",
              items: [
                { id: "glossary", title: "术语表", summary: "为操作员和相关方提供稳定词汇。", pageType: "knowledge", workSurfaceType: "reference", bullets: ["稳定命名", "跨团队清晰", "减少歧义"] }
              ]
            },
            {
              title: "复盘与洞察",
              items: [
                { id: "review-notes", title: "复盘记录", summary: "复盘或事件研判后认知发生了什么变化。", pageType: "knowledge", workSurfaceType: "history", bullets: ["更新的判断", "为什么变了", "还有哪些开放问题"] },
                { id: "insight-library", title: "洞察库", summary: "保存可复用的分析叙事与观察结果。", pageType: "knowledge", workSurfaceType: "reference", bullets: ["叙事输出", "可复用摘要", "进入更深细节"], primaryHref: "/insights", primaryLabel: "打开洞察" }
              ]
            }
          ]
        }
      ]
    };
  }

  return {
    label: "Knowledge",
    subtitle: "Capture explanation and reuse",
    description: "Knowledge is where the platform stops being a raw operations screen and starts accumulating reusable understanding.",
    groups: [
      {
        title: "Explainers",
        clusters: [
          {
            title: "Models and playbooks",
            items: [
              { id: "capability-model", title: "Capability model", summary: "Explain how capabilities, sections, and surfaces fit together.", pageType: "knowledge", workSurfaceType: "reference", bullets: ["Concept explanations", "Operator-facing wording", "Why this structure exists"], primaryHref: "/concepts", primaryLabel: "Open concept browser" },
              { id: "playbooks", title: "Playbooks", summary: "Reusable response and handling patterns.", pageType: "knowledge", workSurfaceType: "reference", bullets: ["Recommended first actions", "Decision support", "Expected outputs"] }
            ]
          },
          {
            title: "Case materials",
            items: [
              { id: "case-briefs", title: "Case briefs", summary: "Compact writeups of recurring situations and what was learned.", pageType: "knowledge", workSurfaceType: "reference", bullets: ["Trigger pattern", "Actions taken", "Useful outcome"] }
            ]
          }
        ]
      },
      {
        title: "Reusable understanding",
        clusters: [
          {
            title: "Shared terms",
            items: [
              { id: "glossary", title: "Glossary", summary: "Shared terms for operators and stakeholders.", pageType: "knowledge", workSurfaceType: "reference", bullets: ["Stable naming", "Cross-team clarity", "Avoided ambiguity"] }
            ]
          },
          {
            title: "Review and insights",
            items: [
              { id: "review-notes", title: "Review notes", summary: "What changed in understanding after review or incident work.", pageType: "knowledge", workSurfaceType: "history", bullets: ["Updated judgment", "Why it changed", "What stays open"] },
              { id: "insight-library", title: "Insight library", summary: "Saved analytical narratives and operator-facing observations.", pageType: "knowledge", workSurfaceType: "reference", bullets: ["Narrative outputs", "Reusable summaries", "Links to deeper detail"], primaryHref: "/insights", primaryLabel: "Open insights" }
            ]
          }
        ]
      }
    ]
  };
}
