"use client";

import { useMemo, useState } from "react";
import { Button } from "./ui/button";
import { getPriorityQueueSamples } from "./services-page-samples";
import ServicesPageTemplate, {
  type ServicesFeedItem,
  type ServicesMetricItem
} from "./services-page-template";
import WorkSurfaceQueue from "./work-surfaces/work-surface-queue";

type EventsPriorityQueueProps = {
  locale: "en" | "zh";
  metrics: ServicesMetricItem[];
  feed: ServicesFeedItem[];
};

export default function ServicesPageEventsPriorityQueue({
  locale,
  metrics,
  feed
}: EventsPriorityQueueProps) {
  const [priorityFilter, setPriorityFilter] = useState<"all" | "P1" | "P2">("all");
  const items = useMemo(() => getPriorityQueueSamples(locale), [locale]);

  const filteredItems = useMemo(
    () => items.filter((item) => (priorityFilter === "all" ? true : item.priority === priorityFilter)),
    [items, priorityFilter]
  );

  return (
    <ServicesPageTemplate
      topGridClassName="grid gap-4 xl:grid-cols-[minmax(0,1.15fr)_minmax(0,0.95fr)]"
      leadEyebrow={locale === "zh" ? "优先队列工作面" : "Priority queue workspace"}
      leadTitle={
        locale === "zh"
          ? "把当前最需要先处理的事件收进一个优先队列"
          : "Pull the most urgent events into a single priority queue"
      }
      leadDescription={
        locale === "zh"
          ? "这不是事件列表，而是操作顺序面。操作员应该先在这里决定先看什么、谁认领、下一步进入哪个工作流。"
          : "This is not just an event list. It is the operator ordering surface for what to inspect first, who owns it, and which workflow comes next."
      }
      asideEyebrow={locale === "zh" ? "队列重点" : "Queue focus"}
      asidePoints={[
        locale === "zh" ? "先按优先级看队列，不要直接进入明细页。" : "Read the queue in priority order before entering detail pages.",
        locale === "zh" ? "认领和状态推进要保持同一工作面里完成。" : "Ownership and state progression should stay on the same surface.",
        locale === "zh" ? "只有需要深查时才进入关联或时间线。" : "Move into correlation or timeline only when deeper inspection is required."
      ]}
      metrics={metrics}
      feedEyebrow={locale === "zh" ? "队列上下文" : "Queue context"}
      feedItems={feed}
      feedGridClassName="mt-4 grid gap-3 xl:grid-cols-2"
      mainSurface={
        <WorkSurfaceQueue
          eyebrow={locale === "zh" ? "待处理队列" : "Open queue"}
          title={locale === "zh" ? "Priority queue" : "Priority queue"}
          description={
            locale === "zh"
              ? "这里后续应承接认领、状态推进、分诊入口和队列重排。"
              : "This surface should later host ownership, status progression, triage entry, and queue reordering."
          }
          items={filteredItems}
          ownerLabel={locale === "zh" ? "负责人" : "Owner"}
          nextStepLabel={locale === "zh" ? "下一步" : "Next step"}
          idLabel={locale === "zh" ? "队列编号" : "Queue id"}
          toolbar={
            <>
              <Button type="button" variant={priorityFilter === "all" ? "subtle" : "outline"} size="sm" onClick={() => setPriorityFilter("all")}>
                All
              </Button>
              <Button type="button" variant={priorityFilter === "P1" ? "subtle" : "outline"} size="sm" onClick={() => setPriorityFilter("P1")}>
                P1
              </Button>
              <Button type="button" variant={priorityFilter === "P2" ? "subtle" : "outline"} size="sm" onClick={() => setPriorityFilter("P2")}>
                P2
              </Button>
            </>
          }
        />
      }
    />
  );
}
