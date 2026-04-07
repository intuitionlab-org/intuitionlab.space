import type { Locale } from "@lib/i18n";
import type { CapabilityDefinition } from "./types";

export function createOverviewCapability(locale: Locale): Omit<CapabilityDefinition, "id" | "icon"> {
  if (locale === "zh") {
    return {
      label: "总览",
      subtitle: "系统态势",
      description: "先看系统当前在做什么、共享状态处于什么位置、操作员下一步应从哪里进入。",
      entrySectionId: "current-state",
      drawerEnabled: false,
      groups: [
        {
          title: "当前状态",
          clusters: [
            {
              title: "系统态势",
              items: [
                {
                  id: "current-state",
                  title: "当前状态",
                  summary: "快速读取节点状态、策略态势和最新活动。",
                  pageType: "overview",
                  workSurfaceType: "entry",
                  bullets: ["平台健康度与当前运行状态", "共享状态新鲜度与最近更新", "当前推荐的下一步动作"],
                  primaryHref: "/console",
                  primaryLabel: "打开控制台"
                },
                {
                  id: "recent-changes",
                  title: "最近变化",
                  summary: "在进入更深工作区前，先扫一眼值得注意的最近变化。",
                  pageType: "overview",
                  workSurfaceType: "history",
                  bullets: ["最近策略变化", "最近事件压力", "最近运营洞察"]
                }
              ]
            },
            {
              title: "结构观察",
              items: [
                {
                  id: "global-fabric",
                  title: "全局结构",
                  summary: "查看路径节点、全局数据空间和云端应用之间的当前关系。",
                  pageType: "overview",
                  workSurfaceType: "detail",
                  bullets: ["路径节点数量与状态", "全局数据空间行为", "云端节点的续接与订阅"],
                  secondaryHref: "/concepts",
                  secondaryLabel: "查看概念图"
                }
              ]
            }
          ]
        },
        {
          title: "入口区",
          clusters: [
            {
              title: "工作面入口",
              items: [
                {
                  id: "console-entry",
                  title: "控制台入口",
                  summary: "从官网入口直接续接到轻量控制台。",
                  pageType: "overview",
                  workSurfaceType: "entry",
                  bullets: ["从公共入口自然进入操作面", "不打断当前上下文"],
                  primaryHref: "/console",
                  primaryLabel: "进入控制台"
                },
                {
                  id: "service-details",
                  title: "细页入口",
                  summary: "在需要更窄视角时，继续进入已有的服务细页。",
                  pageType: "overview",
                  workSurfaceType: "entry",
                  bullets: ["网关视图", "诱骗视图", "洞察视图"],
                  primaryHref: "/services/acg",
                  primaryLabel: "打开 ACG 细页",
                  secondaryHref: "/services/ddp",
                  secondaryLabel: "打开 DDP 细页"
                }
              ]
            }
          ]
        }
      ]
    };
  }

  return {
    label: "Overview",
    subtitle: "System posture",
    description: "Understand what the distributed system is doing now and where operators should enter next.",
    entrySectionId: "current-state",
    drawerEnabled: false,
    groups: [
      {
        title: "Current state",
        clusters: [
          {
            title: "System posture",
            items: [
              {
                id: "current-state",
                title: "Current state",
                summary: "A quick operational read of node health, policy posture, and the latest activity.",
                pageType: "overview",
                workSurfaceType: "entry",
                bullets: ["Platform health and active runtime state", "Shared-state freshness and last updates", "Suggested next action for the operator"],
                primaryHref: "/console",
                primaryLabel: "Open console"
              },
              {
                id: "recent-changes",
                title: "Recent changes",
                summary: "The most recent changes worth scanning before deeper work begins.",
                pageType: "overview",
                workSurfaceType: "history",
                bullets: ["Latest policy movement", "Latest event pressure", "Latest operator-facing insight"]
              }
            ]
          },
          {
            title: "Structure",
            items: [
              {
                id: "global-fabric",
                title: "Global fabric",
                summary: "How path-side nodes, the shared data space, and the cloud application relate right now.",
                pageType: "overview",
                workSurfaceType: "detail",
                bullets: ["Edge node count and current status", "Shared data-space behavior", "Cloud-node continuity and subscriptions"],
                secondaryHref: "/concepts",
                secondaryLabel: "Review concepts"
              }
            ]
          }
        ]
      },
      {
        title: "Entry points",
        clusters: [
          {
            title: "Surface entry",
            items: [
              {
                id: "console-entry",
                title: "Console entry",
                summary: "Jump from website browsing into the lighter operating surface.",
                pageType: "overview",
                workSurfaceType: "entry",
                bullets: ["Direct continuity into the console", "No context break from public surface to operator surface"],
                primaryHref: "/console",
                primaryLabel: "Go to console"
              },
              {
                id: "service-details",
                title: "Service detail entry",
                summary: "Move into the still-available service-specific detail pages when a narrower view is needed.",
                pageType: "overview",
                workSurfaceType: "entry",
                bullets: ["Gateway view", "Deception view", "Insights view"],
                primaryHref: "/services/acg",
                primaryLabel: "Open ACG detail",
                secondaryHref: "/services/ddp",
                secondaryLabel: "Open DDP detail"
              }
            ]
          }
        ]
      }
    ]
  };
}
