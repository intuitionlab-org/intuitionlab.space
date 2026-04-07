import type { Locale } from "@lib/i18n";
import type { CapabilityDefinition } from "./types";

export function createPoliciesCapability(locale: Locale): Omit<CapabilityDefinition, "id" | "icon"> {
  if (locale === "zh") {
    return {
      label: "策略",
      subtitle: "定义并发布控制",
      description: "策略按工作面组织，而不是藏在底层产品边界里。",
      groups: [
        {
          title: "策略集合",
          clusters: [
            {
              title: "暴露与访问",
              items: [
                { id: "exposure-policies", title: "暴露策略", summary: "约束哪些对象可以保持对外可达。", pageType: "operations", workSurfaceType: "list", bullets: ["暴露态势与发布规则", "恢复与回滚钩子", "共享状态发布路径"] },
                { id: "access-policies", title: "访问策略", summary: "约束接入路径上的控制动作。", pageType: "operations", workSurfaceType: "list", bullets: ["进入条件", "路径处理方式", "操作员复核点"] }
              ]
            },
            {
              title: "响应与模板",
              items: [
                { id: "response-policies", title: "响应策略", summary: "当事件或信号出现时如何响应。", pageType: "operations", workSurfaceType: "workflow", bullets: ["事件驱动动作", "升级阈值", "人工确认点"] },
                { id: "template-library", title: "模板库", summary: "第一次部署时可直接套用的策略模板。", pageType: "operations", workSurfaceType: "list", bullets: ["起步模板", "可复核默认值", "快速上手"] }
              ]
            }
          ]
        },
        {
          title: "生命周期",
          clusters: [
            {
              title: "编辑与复核",
              items: [
                { id: "drafts", title: "草稿", summary: "仍在编辑和复核中的策略。", pageType: "operations", workSurfaceType: "list", bullets: ["当前未发布内容", "谁在编辑", "最近改了什么"] },
                { id: "reviews", title: "复核", summary: "策略提升前的复核队列。", pageType: "operations", workSurfaceType: "queue", bullets: ["当前阻塞项", "审批轨迹", "待确认项"] }
              ]
            },
            {
              title: "发布与回滚",
              items: [
                { id: "publish-history", title: "发布记录", summary: "已发布变化与其生效路径。", pageType: "operations", workSurfaceType: "history", bullets: ["发布了什么", "何时发布", "在哪些节点生效"] },
                { id: "rollback-history", title: "回滚记录", summary: "被撤回或逆转的策略动作。", pageType: "operations", workSurfaceType: "history", bullets: ["回滚原因", "回滚操作者", "恢复的状态"] },
                { id: "effective-state", title: "当前生效态", summary: "当前全局共享运行态中真正生效的策略。", pageType: "operations", workSurfaceType: "detail", bullets: ["当前 live 版本", "节点传播情况", "共享状态确认"] }
              ]
            }
          ]
        }
      ]
    };
  }

  return {
    label: "Policies",
    subtitle: "Define and publish control",
    description: "Policies are grouped here as a working surface rather than hidden inside an underlying product boundary.",
    groups: [
      {
        title: "Policy sets",
        clusters: [
          {
            title: "Exposure and access",
            items: [
              { id: "exposure-policies", title: "Exposure policies", summary: "Rules that shape what can stay externally reachable.", pageType: "operations", workSurfaceType: "list", bullets: ["Exposure posture and release rules", "Recovery and rollback hooks", "Shared-state publication path"] },
              { id: "access-policies", title: "Access policies", summary: "Rules that govern access posture and path-side decisions.", pageType: "operations", workSurfaceType: "list", bullets: ["Entry conditions", "Path treatment", "Operator review points"] }
            ]
          },
          {
            title: "Response and templates",
            items: [
              { id: "response-policies", title: "Response policies", summary: "Rules that shape reactions when events or signals appear.", pageType: "operations", workSurfaceType: "workflow", bullets: ["Event-driven action", "Escalation thresholds", "Operator acknowledgement"] },
              { id: "template-library", title: "Template library", summary: "Reusable starting policy templates for first deployments.", pageType: "operations", workSurfaceType: "list", bullets: ["Starter patterns", "Reviewable defaults", "Fast operator onboarding"] }
            ]
          }
        ]
      },
      {
        title: "Lifecycle",
        clusters: [
          {
            title: "Draft and review",
            items: [
              { id: "drafts", title: "Drafts", summary: "Policies under active editing and review.", pageType: "operations", workSurfaceType: "list", bullets: ["What is not published yet", "Who is editing", "What changed last"] },
              { id: "reviews", title: "Reviews", summary: "Review queues before policies are promoted.", pageType: "operations", workSurfaceType: "queue", bullets: ["Current blockers", "Approval trail", "Pending acknowledgements"] }
            ]
          },
          {
            title: "Release state",
            items: [
              { id: "publish-history", title: "Publish history", summary: "The history of published changes and their rollout trail.", pageType: "operations", workSurfaceType: "history", bullets: ["What was released", "When it was released", "Where it was applied"] },
              { id: "rollback-history", title: "Rollback history", summary: "The history of withdrawn or reversed policy actions.", pageType: "operations", workSurfaceType: "history", bullets: ["Rollback cause", "Rollback operator", "Restored state"] },
              { id: "effective-state", title: "Effective state", summary: "What policy is actually in force across the shared runtime.", pageType: "operations", workSurfaceType: "detail", bullets: ["Current live version", "Node-level spread", "Shared-state confirmation"] }
            ]
          }
        ]
      }
    ]
  };
}
