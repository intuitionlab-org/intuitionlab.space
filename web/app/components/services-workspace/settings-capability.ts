import type { Locale } from "@lib/i18n";
import type { CapabilityDefinition } from "./types";

export function createSettingsCapability(locale: Locale): Omit<CapabilityDefinition, "id" | "icon"> {
  if (locale === "zh") {
    return {
      label: "设置",
      subtitle: "调整运行与集成",
      description: "设置围绕分布式系统本身，而不是围绕某个底层产品子模块。",
      groups: [
        {
          title: "节点与运行",
          clusters: [
            {
              title: "节点形态",
              items: [
                { id: "node-settings", title: "节点设置", summary: "配置节点级运行形态与本地行为。", pageType: "settings", workSurfaceType: "form", bullets: ["运行姿态", "节点身份", "激活保护"] },
                { id: "runtime-parameters", title: "运行参数", summary: "调整系统级运行参数。", pageType: "settings", workSurfaceType: "form", bullets: ["共享默认值", "本地覆盖", "校验点"] }
              ]
            },
            {
              title: "路径集成",
              items: [
                { id: "path-integration", title: "路径集成", summary: "配置路径侧集成方式。", pageType: "settings", workSurfaceType: "form", bullets: ["串行或旁路模式", "平台集成", "操作员控制"] }
              ]
            }
          ]
        },
        {
          title: "外部连接",
          clusters: [
            {
              title: "连接与通知",
              items: [
                { id: "connectors", title: "连接器", summary: "管理云端节点或其他节点的外部连接。", pageType: "settings", workSurfaceType: "list", bullets: ["连接端点", "访问状态", "故障处理"] },
                { id: "notifications", title: "通知", summary: "配置信号如何对外送达。", pageType: "settings", workSurfaceType: "form", bullets: ["通道", "阈值", "接收规则"] }
              ]
            },
            {
              title: "身份控制",
              items: [
                { id: "identity-access", title: "身份与访问", summary: "控制谁可以操作哪些能力工作面。", pageType: "settings", workSurfaceType: "list", bullets: ["操作员身份", "角色边界", "访问路径"] }
              ]
            }
          ]
        }
      ]
    };
  }

  return {
    label: "Settings",
    subtitle: "Shape runtime and integration",
    description: "Settings group the pieces that tune the distributed system itself rather than an individual low-level product slice.",
    groups: [
      {
        title: "Node and runtime",
        clusters: [
          {
            title: "Node posture",
            items: [
              { id: "node-settings", title: "Node settings", summary: "Configure node-level runtime shape and local behavior.", pageType: "settings", workSurfaceType: "form", bullets: ["Runtime posture", "Node identity", "Activation guardrails"] },
              { id: "runtime-parameters", title: "Runtime parameters", summary: "Adjust system-wide operating parameters.", pageType: "settings", workSurfaceType: "form", bullets: ["Shared defaults", "Local overrides", "Verification points"] }
            ]
          },
          {
            title: "Path integration",
            items: [
              { id: "path-integration", title: "Path integration", summary: "Configure path-side integration choices.", pageType: "settings", workSurfaceType: "form", bullets: ["Serial or bypass mode", "Platform integration", "Operator controls"] }
            ]
          }
        ]
      },
      {
        title: "External links",
        clusters: [
          {
            title: "Connectors and delivery",
            items: [
              { id: "connectors", title: "Connectors", summary: "Manage where the cloud node or other nodes connect out.", pageType: "settings", workSurfaceType: "list", bullets: ["Connector endpoints", "Access state", "Failure handling"] },
              { id: "notifications", title: "Notifications", summary: "Shape how signals are delivered outward.", pageType: "settings", workSurfaceType: "form", bullets: ["Channels", "Thresholds", "Recipient rules"] }
            ]
          },
          {
            title: "Identity control",
            items: [
              { id: "identity-access", title: "Identity and access", summary: "Who can operate which capability surfaces.", pageType: "settings", workSurfaceType: "list", bullets: ["Operator identity", "Role boundaries", "Access path"] }
            ]
          }
        ]
      }
    ]
  };
}
