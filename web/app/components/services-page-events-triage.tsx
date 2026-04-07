"use client";

import ServicesPageTemplate, {
  type ServicesFeedItem,
  type ServicesMetricItem
} from "./services-page-template";
import WorkSurfaceWorkflow from "./work-surfaces/work-surface-workflow";

type EventsTriageProps = {
  locale: "en" | "zh";
  metrics: ServicesMetricItem[];
  feed: ServicesFeedItem[];
};

export default function ServicesPageEventsTriage({
  locale,
  metrics,
  feed
}: EventsTriageProps) {
  const lanes =
    locale === "zh"
      ? [
          { id: "lane-intake", title: "接收", detail: "确认事件是否进入当前待处理范围，并决定是否需要立刻认领。", status: "open" },
          { id: "lane-assess", title: "评估", detail: "根据事件来源、命中面和最近策略态势判断优先级。", status: "active" },
          { id: "lane-route", title: "路由", detail: "决定进入关联、时间线、策略调整还是直接关闭。", status: "next" },
          { id: "lane-close", title: "收敛", detail: "记录结论、责任人和后续工作，确保下一步清晰。", status: "pending" }
        ]
      : [
          { id: "lane-intake", title: "Intake", detail: "Confirm the event belongs in the current handling set and decide whether it needs immediate ownership.", status: "open" },
          { id: "lane-assess", title: "Assess", detail: "Judge the event priority from source, hit surface, and recent policy posture.", status: "active" },
          { id: "lane-route", title: "Route", detail: "Choose whether to move into correlation, timeline, policy adjustment, or direct closure.", status: "next" },
          { id: "lane-close", title: "Close", detail: "Record verdict, owner, and follow-up work so the next move remains explicit.", status: "pending" }
        ];

  return (
    <div className="space-y-5">
      <ServicesPageTemplate
        topGridClassName="grid gap-4 xl:grid-cols-[minmax(0,1.15fr)_minmax(0,0.95fr)]"
        leadEyebrow={locale === "zh" ? "分诊工作面" : "Triage workspace"}
        leadTitle={
          locale === "zh"
            ? "把事件接收、评估、路由和收敛收进同一流程"
            : "Keep event intake, assessment, routing, and closure inside one flow"
        }
        leadDescription={
          locale === "zh"
            ? "这个页面后续应成为操作员的首轮分诊面，而不是另一张普通事件表。"
            : "This page should become the operator's first-pass triage surface rather than another ordinary event table."
        }
        asideEyebrow={locale === "zh" ? "决策点" : "Decision points"}
        asidePoints={[
          locale === "zh" ? "先判断是否需要立刻认领。" : "Decide first whether the item needs immediate ownership.",
          locale === "zh" ? "再根据命中面决定进入哪个后续工作流。" : "Then choose the next workflow from the hit surface and recent posture.",
          locale === "zh" ? "分诊页应保留可追溯的结论输出。" : "The triage surface should preserve a traceable verdict."
        ]}
        metrics={metrics}
        feedEyebrow={locale === "zh" ? "最近流程" : "Recent workflow"}
        feedItems={feed}
        feedGridClassName="mt-4 grid gap-3 xl:grid-cols-2"
      />

      <WorkSurfaceWorkflow
        eyebrow={locale === "zh" ? "分诊流程" : "Triage flow"}
        title={locale === "zh" ? "Event triage" : "Event triage"}
        description={
          locale === "zh"
            ? "这里后续应承接状态推进、认领动作和移交记录。"
            : "This surface should later host status progression, ownership actions, and routing records."
        }
        lanes={lanes}
      />
    </div>
  );
}
