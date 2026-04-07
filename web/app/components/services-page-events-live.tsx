"use client";

import ServicesPageTemplate, {
  type ServicesFeedItem,
  type ServicesMetricItem
} from "./services-page-template";

type EventsLiveProps = {
  locale: "en" | "zh";
  metrics: ServicesMetricItem[];
  feed: ServicesFeedItem[];
};

export default function ServicesPageEventsLive({
  locale,
  metrics,
  feed
}: EventsLiveProps) {
  return (
    <ServicesPageTemplate
      topGridClassName="grid gap-4 xl:grid-cols-[minmax(0,1.15fr)_minmax(0,0.95fr)]"
      leadEyebrow={locale === "zh" ? "实时事件工作面" : "Live event workspace"}
      leadTitle={
        locale === "zh"
          ? "先看事件压力，再决定要不要进入更深的分诊或关联流程"
          : "Read event pressure first, then decide whether deeper triage or correlation is needed"
      }
      leadDescription={
        locale === "zh"
          ? "实时事件页不是报告页，而是操作员的当前态势页。它应该先让人看见风险层级、最近事件和下一步动作。"
          : "The live event page is not a report. It is an operator's current posture surface that should foreground risk level, recent events, and the next move."
      }
      asideEyebrow={locale === "zh" ? "事件优先级" : "Priority lens"}
      asidePoints={[
        locale === "zh" ? "先看最新高风险项。" : "Read the latest high-risk items first.",
        locale === "zh" ? "再判断是否需要进入分诊或关联。" : "Then decide whether triage or correlation is required.",
        locale === "zh" ? "最后再进入更深的复盘或关闭流程。" : "Only then move into retrospective or closure work."
      ]}
      metrics={metrics}
      feedEyebrow={locale === "zh" ? "当前事件流" : "Current event stream"}
      feedItems={feed}
      feedGridClassName="mt-4 grid gap-3 xl:grid-cols-2"
    />
  );
}
