"use client";

import ServicesPageTemplate, {
  type ServicesFeedItem,
  type ServicesMetricItem
} from "./services-page-template";

type LogsAuditProps = {
  locale: "en" | "zh";
  metrics: ServicesMetricItem[];
  feed: ServicesFeedItem[];
};

export default function ServicesPageLogsAudit({
  locale,
  metrics,
  feed
}: LogsAuditProps) {
  return (
    <ServicesPageTemplate
      topGridClassName="grid gap-4 xl:grid-cols-[minmax(0,1.15fr)_minmax(0,0.95fr)]"
      leadEyebrow={locale === "zh" ? "审计工作面" : "Audit workspace"}
      leadTitle={locale === "zh" ? "谁改了什么、何时改、从哪里改" : "Who changed what, when, and from where"}
      leadDescription={
        locale === "zh"
          ? "审计日志页的重点不是单纯堆原始行，而是先把变更责任、动作类型和受影响对象压成可追溯的审计面。"
          : "The audit view is not just a pile of raw lines. It compresses actor, action type, and affected object into a traceable surface first."
      }
      asideEyebrow={locale === "zh" ? "典型追问" : "Typical follow-ups"}
      asidePoints={[
        locale === "zh" ? "这次动作是谁发起的？" : "Who initiated this action?",
        locale === "zh" ? "影响到了哪些对象或策略？" : "Which object or policy did it affect?",
        locale === "zh" ? "后续是否触发了事件或回滚？" : "Did it trigger an event or rollback afterward?"
      ]}
      metrics={metrics}
      feedEyebrow={locale === "zh" ? "最近审计轨迹" : "Recent audit trail"}
      feedItems={feed}
      feedGridClassName="mt-4 space-y-3"
    />
  );
}
