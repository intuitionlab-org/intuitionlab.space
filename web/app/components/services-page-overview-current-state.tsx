"use client";

import ServicesPageTemplate, {
  type ServicesFeedItem,
  type ServicesMetricItem
} from "./services-page-template";

type OverviewCurrentStateProps = {
  locale: "en" | "zh";
  metrics: ServicesMetricItem[];
  feed: ServicesFeedItem[];
};

export default function ServicesPageOverviewCurrentState({
  locale,
  metrics,
  feed
}: OverviewCurrentStateProps) {
  return (
    <ServicesPageTemplate
      topGridClassName="grid gap-4 xl:grid-cols-[minmax(0,1.25fr)_minmax(0,0.85fr)]"
      leadEyebrow={locale === "zh" ? "当前系统面" : "Current system surface"}
      leadTitle={
        locale === "zh"
          ? "把当前状态、共享状态和下一步动作放在同一屏内"
          : "Bring runtime state, shared state, and the next move into one view"
      }
      leadDescription={
        locale === "zh"
          ? "这一页不讲概念，而是帮助操作者回答三个问题：现在系统在什么状态、当前最值得看的变化是什么、下一步应该进入哪个工作区。"
          : "This page is not here to explain concepts. It helps an operator answer three things: what state the system is in, what changed recently, and where to go next."
      }
      asideEyebrow={locale === "zh" ? "推荐动作" : "Recommended move"}
      asideTitle={locale === "zh" ? "先扫一眼策略和事件，再决定是否进入控制台。" : "Check policy and event posture first, then decide whether to enter the console."}
      asidePoints={[
        locale === "zh" ? "如果策略对象正在变化，先进入策略工作区。" : "If policy objects are moving, enter Policies first.",
        locale === "zh" ? "如果事件压力正在上升，优先进入事件工作区。" : "If event pressure is rising, move into Events first."
      ]}
      metrics={metrics}
      feedEyebrow={locale === "zh" ? "最近变化" : "Recent changes"}
      feedItems={feed}
      feedGridClassName="mt-4 grid gap-3 xl:grid-cols-3"
      feedHelperText={
        locale === "zh"
          ? "进入深层工作区前，先统一扫过这批最近项。"
          : "Scan these items before moving into deeper workspaces."
      }
    />
  );
}
