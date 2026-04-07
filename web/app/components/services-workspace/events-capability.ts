import type { Locale } from "@lib/i18n";
import type { CapabilityDefinition } from "./types";

export function createEventsCapability(locale: Locale): Omit<CapabilityDefinition, "id" | "icon"> {
  if (locale === "zh") {
    return {
      label: "事件",
      subtitle: "看见发生了什么",
      description: "事件聚合值得被关注、排序和导入动作的发生项。",
      groups: [
        {
          title: "当前事件窗口",
          clusters: [
            {
              title: "事件流",
              items: [
                { id: "live-events", title: "实时事件", summary: "进入共享系统面的最新事件流。", pageType: "operations", workSurfaceType: "queue", bullets: ["最新信号", "风险分组", "建议处置路径"] },
                { id: "subscriptions", title: "订阅面", summary: "当前事件订阅和分发出口。", pageType: "operations", workSurfaceType: "list", bullets: ["订阅了什么", "送到哪里", "如何扇出"] }
              ]
            },
            {
              title: "优先处理",
              items: [
                { id: "priority-queue", title: "优先队列", summary: "当前最值得先处理的事件。", pageType: "operations", workSurfaceType: "queue", bullets: ["优先级排序", "未解决压力", "确认入口"] }
              ]
            }
          ]
        },
        {
          title: "研判与处置",
          clusters: [
            {
              title: "首轮判断",
              items: [
                { id: "triage", title: "分诊", summary: "对事件做首轮判断和路由。", pageType: "operations", workSurfaceType: "workflow", bullets: ["分诊清单", "状态归类", "移交路径"] },
                { id: "resolution", title: "收敛", summary: "跟踪事件关闭与后续动作。", pageType: "operations", workSurfaceType: "workflow", bullets: ["结论路径", "责任人", "后续工作"] }
              ]
            },
            {
              title: "深入分析",
              items: [
                { id: "correlation", title: "关联", summary: "把事件与策略、日志和运行变化关联起来。", pageType: "operations", workSurfaceType: "detail", bullets: ["跨面关联", "相关上下文", "共享状态引用"] },
                { id: "timeline", title: "时间线", summary: "重建事件在节点和动作之间的推进过程。", pageType: "operations", workSurfaceType: "history", bullets: ["顺序还原", "命中策略", "操作员干预"] }
              ]
            }
          ]
        }
      ]
    };
  }

  return {
    label: "Events",
    subtitle: "See what happened",
    description: "Events group the things operators should notice, prioritize, and route into action.",
    groups: [
      {
        title: "Current event windows",
        clusters: [
          {
            title: "Event flow",
            items: [
              { id: "live-events", title: "Live events", summary: "Latest event flow entering the shared system surface.", pageType: "operations", workSurfaceType: "queue", bullets: ["Latest incoming signals", "Risk grouping", "Suggested disposition paths"] },
              { id: "subscriptions", title: "Subscriptions", summary: "Current event subscription surfaces and operator feeds.", pageType: "operations", workSurfaceType: "list", bullets: ["What is being subscribed", "Which channel receives it", "How it fans out"] }
            ]
          },
          {
            title: "Priority work",
            items: [
              { id: "priority-queue", title: "Priority queue", summary: "The events worth operator attention first.", pageType: "operations", workSurfaceType: "queue", bullets: ["Priority ordering", "Unresolved pressure", "Acknowledge path"] }
            ]
          }
        ]
      },
      {
        title: "Investigation",
        clusters: [
          {
            title: "First pass",
            items: [
              { id: "triage", title: "Triage", summary: "First-pass event judgement and routing.", pageType: "operations", workSurfaceType: "workflow", bullets: ["Triage checklist", "Status grouping", "Hand-off path"] },
              { id: "resolution", title: "Resolution", summary: "Track closure and next-step decisions.", pageType: "operations", workSurfaceType: "workflow", bullets: ["Verdict path", "Owner", "Follow-up work"] }
            ]
          },
          {
            title: "Deeper analysis",
            items: [
              { id: "correlation", title: "Correlation", summary: "Connect events to policies, logs, and related runtime changes.", pageType: "operations", workSurfaceType: "detail", bullets: ["Cross-surface linkage", "Related context", "Shared-state references"] },
              { id: "timeline", title: "Timeline", summary: "Reconstruct event progression across nodes and actions.", pageType: "operations", workSurfaceType: "history", bullets: ["Event ordering", "Policy matches", "Operator interventions"] }
            ]
          }
        ]
      }
    ]
  };
}
