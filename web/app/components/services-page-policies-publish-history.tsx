"use client";

import { useMemo, useState } from "react";
import { Button } from "./ui/button";
import { getPublishHistorySamples } from "./services-page-samples";
import ServicesPageTemplate, {
  type ServicesFeedItem,
  type ServicesMetricItem
} from "./services-page-template";
import WorkSurfaceTimeline from "./work-surfaces/work-surface-timeline";

type PoliciesPublishHistoryProps = {
  locale: "en" | "zh";
  metrics: ServicesMetricItem[];
  feed: ServicesFeedItem[];
};

export default function ServicesPagePoliciesPublishHistory({
  locale,
  metrics,
  feed
}: PoliciesPublishHistoryProps) {
  const [range, setRange] = useState<"24h" | "7d" | "30d">("7d");
  const entries = useMemo(() => getPublishHistorySamples(locale), [locale]);

  const filteredEntries = useMemo(() => {
    if (range === "24h") {
      return entries.slice(0, 1);
    }
    if (range === "7d") {
      return entries.slice(0, 2);
    }
    return entries;
  }, [entries, range]);

  return (
    <ServicesPageTemplate
      topGridClassName="grid gap-4 xl:grid-cols-[minmax(0,1.15fr)_minmax(0,0.95fr)]"
      leadEyebrow={locale === "zh" ? "发布历史工作面" : "Publish history workspace"}
      leadTitle={
        locale === "zh"
          ? "把发布顺序、发布人和生效范围放到同一条历史线上"
          : "Keep release order, actor, and effective scope on one history line"
      }
      leadDescription={
        locale === "zh"
          ? "这个页面后续应成为策略历史总表：帮助操作者知道什么时候发布了什么、为什么发布，以及发布后影响到了哪一批节点。"
          : "This page should become the policy history ledger: what was published, why, and which nodes were affected after the release."
      }
      asideEyebrow={locale === "zh" ? "历史重点" : "History focus"}
      asidePoints={[
        locale === "zh" ? "先确认时间顺序，再看影响范围。" : "Confirm ordering first, then inspect affected scope.",
        locale === "zh" ? "回滚判断应和发布记录保持可追溯关联。" : "Rollback decisions should stay traceable against the release record.",
        locale === "zh" ? "历史页不负责编辑，只负责追溯。" : "The history view tracks releases; it does not edit them."
      ]}
      metrics={metrics}
      feedEyebrow={locale === "zh" ? "历史轨迹" : "History trail"}
      feedItems={feed}
      feedGridClassName="mt-4 grid gap-3 xl:grid-cols-4"
      mainSurface={
        <div className="space-y-4">
          <WorkSurfaceTimeline
            eyebrow={locale === "zh" ? "发布时间线" : "Release timeline"}
            title={locale === "zh" ? "Publish history" : "Publish history"}
            description={
              locale === "zh"
                ? "这里后续应承接版本、发布人、生效范围和回滚关联。"
                : "This surface should later include version, actor, effective scope, and rollback linkage."
            }
            entries={filteredEntries}
          />
          <div className="flex justify-end gap-2">
            {(["24h", "7d", "30d"] as const).map((item) => (
              <Button
                key={item}
                type="button"
                size="sm"
                variant={range === item ? "subtle" : "outline"}
                onClick={() => setRange(item)}
              >
                {item}
              </Button>
            ))}
          </div>
        </div>
      }
    />
  );
}
