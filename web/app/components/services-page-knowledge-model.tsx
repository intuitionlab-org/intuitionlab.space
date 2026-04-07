"use client";

import ServicesPageTemplate, {
  type ServicesFeedItem,
  type ServicesMetricItem
} from "./services-page-template";

type KnowledgeModelProps = {
  locale: "en" | "zh";
  metrics: ServicesMetricItem[];
  feed: ServicesFeedItem[];
};

export default function ServicesPageKnowledgeModel({
  locale,
  metrics,
  feed
}: KnowledgeModelProps) {
  return (
    <ServicesPageTemplate
      topGridClassName="grid gap-4 xl:grid-cols-[minmax(0,1.15fr)_minmax(0,0.95fr)]"
      leadEyebrow={locale === "zh" ? "能力模型说明" : "Capability model"}
      leadTitle={
        locale === "zh"
          ? "把能力、子区、事件和记录的关系稳定表达出来"
          : "Make the relationship between capabilities, sections, events, and records stable and reusable"
      }
      leadDescription={
        locale === "zh"
          ? "知识页应该承担解释职责：为什么工作台这样分区、这些区如何连接、哪些对象应该从哪个能力入口进入。"
          : "The knowledge surface should explain why the workspace is partitioned this way, how the pieces connect, and which object should enter through which capability."
      }
      asideEyebrow={locale === "zh" ? "说明职责" : "Explanation duty"}
      asidePoints={[
        locale === "zh" ? "统一术语。" : "Unify terms.",
        locale === "zh" ? "稳定路径。" : "Stabilize navigation paths.",
        locale === "zh" ? "减少误解。" : "Reduce interpretation drift."
      ]}
      metrics={metrics}
      feedEyebrow={locale === "zh" ? "最近知识项" : "Recent knowledge items"}
      feedItems={feed}
      feedGridClassName="mt-4 grid gap-3 xl:grid-cols-2"
    />
  );
}
