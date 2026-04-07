import type { Locale } from "@lib/i18n";
import type { CapabilityDefinition } from "./types";

export function createLogsCapability(locale: Locale): Omit<CapabilityDefinition, "id" | "icon"> {
  if (locale === "zh") {
    return {
      label: "日志",
      subtitle: "保留原始记录",
      description: "日志和事件分开，确保原始记录、操作轨迹和后续解释仍可获得。",
      groups: [
        {
          title: "记录流",
          clusters: [
            {
              title: "访问与命中",
              items: [
                { id: "access-logs", title: "访问日志", summary: "路径与节点侧的原始访问记录。", pageType: "operations", workSurfaceType: "list", bullets: ["请求或路径轨迹", "节点侧观察", "保留范围"] },
                { id: "hit-logs", title: "命中日志", summary: "策略、规则或运行时命中记录。", pageType: "operations", workSurfaceType: "list", bullets: ["命中策略", "命中节点", "观察结果"] }
              ]
            },
            {
              title: "审计与执行",
              items: [
                { id: "audit-logs", title: "审计日志", summary: "谁改了什么、何时改、从哪里改。", pageType: "operations", workSurfaceType: "history", bullets: ["操作者", "动作", "受影响对象"] },
                { id: "execution-logs", title: "执行日志", summary: "系统或操作员执行动作后的过程记录。", pageType: "operations", workSurfaceType: "history", bullets: ["动作轨迹", "执行结果", "错误面"] }
              ]
            }
          ]
        },
        {
          title: "追溯工作",
          clusters: [
            {
              title: "查询与保留",
              items: [
                { id: "search", title: "检索", summary: "为后续回看提供检索与取回入口。", pageType: "operations", workSurfaceType: "list", bullets: ["快速检索", "保存筛选", "重复查询"] },
                { id: "retention", title: "保留", summary: "控制日志保留时间和可访问范围。", pageType: "operations", workSurfaceType: "workflow", bullets: ["保留窗口", "归档状态", "可见性规则"] }
              ]
            },
            {
              title: "导出与校验",
              items: [
                { id: "exports", title: "导出", summary: "导出日志片段或追溯包。", pageType: "operations", workSurfaceType: "workflow", bullets: ["追溯包导出", "可分享切片", "外部复核支持"] },
                { id: "integrity", title: "完整性", summary: "确认记录是否仍然完整可信。", pageType: "operations", workSurfaceType: "detail", bullets: ["完整性", "顺序性", "变更轨迹"] }
              ]
            }
          ]
        }
      ]
    };
  }

  return {
    label: "Logs",
    subtitle: "Keep raw records available",
    description: "Logs remain separate from events so raw records, operator trace, and later explanation are still available.",
    groups: [
      {
        title: "Record streams",
        clusters: [
          {
            title: "Access and hits",
            items: [
              { id: "access-logs", title: "Access logs", summary: "Raw access-side records from path and node activity.", pageType: "operations", workSurfaceType: "list", bullets: ["Request or path trace", "Node-side observation", "Retention scope"] },
              { id: "hit-logs", title: "Hit logs", summary: "Policy, rule, or runtime hits recorded against the flow.", pageType: "operations", workSurfaceType: "list", bullets: ["Matched policy", "Matched node", "Observed outcome"] }
            ]
          },
          {
            title: "Audit and execution",
            items: [
              { id: "audit-logs", title: "Audit logs", summary: "Who changed what, when, and from where.", pageType: "operations", workSurfaceType: "history", bullets: ["Actor", "Action", "Affected object"] },
              { id: "execution-logs", title: "Execution logs", summary: "Actions executed by the system or operator.", pageType: "operations", workSurfaceType: "history", bullets: ["Action trail", "Execution result", "Error surface"] }
            ]
          }
        ]
      },
      {
        title: "Trace work",
        clusters: [
          {
            title: "Query and retention",
            items: [
              { id: "search", title: "Search", summary: "Search and retrieval entry points for later review.", pageType: "operations", workSurfaceType: "list", bullets: ["Fast lookups", "Saved filters", "Repeatable queries"] },
              { id: "retention", title: "Retention", summary: "How long logs stay and where they remain accessible.", pageType: "operations", workSurfaceType: "workflow", bullets: ["Retention windows", "Archive state", "Visibility rules"] }
            ]
          },
          {
            title: "Export and integrity",
            items: [
              { id: "exports", title: "Exports", summary: "Export log slices or trace packages when deeper review is required.", pageType: "operations", workSurfaceType: "workflow", bullets: ["Trace package export", "Shareable slices", "External review support"] },
              { id: "integrity", title: "Integrity", summary: "Confidence that records are complete and still trustworthy.", pageType: "operations", workSurfaceType: "detail", bullets: ["Completeness", "Ordering", "Mutation trail"] }
            ]
          }
        ]
      }
    ]
  };
}
