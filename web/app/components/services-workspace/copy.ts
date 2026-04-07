import type { Locale } from "@lib/i18n";
import type { ServicesCopy } from "./types";

const copyEn: ServicesCopy = {
  badge: "Capability shell",
  title: "Services",
  subtitle:
    "Browse the platform as a capability workspace. The left rail exposes what operators can do now; the slide drawer expands into deeper working sections.",
  drawerTitle: "Page directory",
  drawerHint: "Grouped by working area so each capability can carry a deeper page tree without collapsing into a long list.",
  railTitle: "Capabilities",
  contentTitle: "Working panel",
  quickActions: "Quick actions",
  emptyState: "Choose a section from the capability drawer.",
  currentCapability: "Current capability",
  currentSection: "Current section"
};

const copyZh: ServicesCopy = {
  badge: "能力工作台",
  title: "服务",
  subtitle:
    "把服务页作为能力工作台来使用。左栏表达当前能做什么，侧滑面板承接更深的工作区入口，而不是直接暴露底层产品形态。",
  drawerTitle: "页面目录",
  drawerHint: "按工作域组织页面入口，让单个能力可以承载更深的目录结构，而不是堆成一条长列表。",
  railTitle: "能力",
  contentTitle: "工作面",
  quickActions: "快捷入口",
  emptyState: "先从左侧能力项中选择一个子区。",
  currentCapability: "当前能力",
  currentSection: "当前子区"
};

export function getServicesCopy(locale: Locale): ServicesCopy {
  return locale === "zh" ? copyZh : copyEn;
}
