"use client";

import { useMemo, useState } from "react";
import { Button } from "./ui/button";
import { Input } from "./ui/input";
import { getExposurePolicySamples } from "./services-page-samples";
import ServicesPageTemplate, {
  type ServicesFeedItem,
  type ServicesMetricItem
} from "./services-page-template";
import WorkSurfaceTable from "./work-surfaces/work-surface-table";

type PoliciesExposureProps = {
  locale: "en" | "zh";
  metrics: ServicesMetricItem[];
  feed: ServicesFeedItem[];
};

export default function ServicesPagePoliciesExposure({
  locale,
  metrics,
  feed
}: PoliciesExposureProps) {
  const [query, setQuery] = useState("");
  const [modeFilter, setModeFilter] = useState<"all" | "live" | "observe">("all");
  const policies = useMemo(() => getExposurePolicySamples(locale), [locale]);

  const columns =
    locale === "zh"
      ? [{ label: "策略" }, { label: "作用域" }, { label: "模式" }, { label: "最近发布" }, { label: "命中", align: "right" as const }]
      : [{ label: "Policy" }, { label: "Scope" }, { label: "Mode" }, { label: "Last publish" }, { label: "Hits", align: "right" as const }];

  const filteredPolicies = useMemo(
    () =>
      policies.filter((policy) => {
        const matchesMode = modeFilter === "all" ? true : policy.mode === modeFilter;
        const matchesQuery =
          query.trim().length === 0
            ? true
            : `${policy.name} ${policy.scope} ${policy.note}`.toLowerCase().includes(query.toLowerCase());
        return matchesMode && matchesQuery;
      }),
    [modeFilter, policies, query]
  );

  const rows = filteredPolicies.map((policy) => ({
    id: policy.id,
    emphasis: policy.id === "exposure-core",
    cells: [
      <div key="policy">
        <div className="font-semibold text-text-primary">{policy.name}</div>
        <div className="mt-1 text-xs text-text-muted">{policy.note}</div>
      </div>,
      policy.scope,
      policy.modeLabel,
      policy.lastPublish,
      <span key="hits" className="font-semibold text-text-primary">{policy.hits}</span>
    ]
  }));

  return (
    <ServicesPageTemplate
      topGridClassName="grid gap-4 xl:grid-cols-[minmax(0,1.15fr)_minmax(0,0.95fr)]"
      leadEyebrow={locale === "zh" ? "暴露策略工作面" : "Exposure policy workspace"}
      leadTitle={
        locale === "zh"
          ? "把可达对象、发布规则和共享状态传播放进同一工作流"
          : "Keep reachable objects, release rules, and shared-state propagation in one workflow"
      }
      leadDescription={
        locale === "zh"
          ? "这个页面已经进入策略列表工作面：先看当前策略集，再决定是新建、调整、发布还是回滚。"
          : "This surface is now a real policy list workspace: inspect the current policy set first, then decide whether to create, edit, publish, or roll back."
      }
      asideEyebrow={locale === "zh" ? "列表重点" : "List focus"}
      asidePoints={[
        locale === "zh" ? "先按可达面、模式和最近发布筛选。" : "Filter first by surface, mode, and latest publish.",
        locale === "zh" ? "再决定进入编辑、发布还是查看命中。" : "Then decide whether to edit, publish, or inspect hits.",
        locale === "zh" ? "不要把回滚判断和列表浏览混在一起。" : "Keep rollback decisions separate from simple list browsing."
      ]}
      metrics={metrics}
      feedEyebrow={locale === "zh" ? "最近策略活动" : "Recent policy activity"}
      feedItems={feed}
      feedGridClassName="mt-4 grid gap-3 xl:grid-cols-4"
      mainSurface={
        <WorkSurfaceTable
          eyebrow={locale === "zh" ? "策略列表" : "Policy list"}
          title={locale === "zh" ? "Security policies" : "Security policies"}
          description={
            locale === "zh"
              ? "这里承接真实策略表、筛选、发布和命中入口。"
              : "This surface should host the real policy table, filters, publish actions, and hit entry points."
          }
          toolbar={
            <div className="flex w-full items-center justify-end gap-3">
              <div className="w-full max-w-[16rem]">
                <Input
                  placeholder={locale === "zh" ? "检索策略名或目标" : "Search policy name or target"}
                  value={query}
                  onChange={(event) => setQuery(event.target.value)}
                />
              </div>
              <Button
                type="button"
                variant={modeFilter === "live" ? "subtle" : "outline"}
                size="sm"
                onClick={() => setModeFilter("live")}
              >
                {locale === "zh" ? "只看生效中" : "Live only"}
              </Button>
              <Button
                type="button"
                variant={modeFilter === "observe" ? "subtle" : "outline"}
                size="sm"
                onClick={() => setModeFilter("observe")}
              >
                {locale === "zh" ? "只看观察中" : "Observe only"}
              </Button>
              <Button type="button" size="sm">
                {locale === "zh" ? "新建策略" : "New policy"}
              </Button>
            </div>
          }
          columns={columns}
          rows={rows}
          footer={
            <div className="flex flex-wrap items-center justify-between gap-3 text-sm text-text-muted">
              <div>
                {locale === "zh"
                  ? "点击策略名进入详情，点击命中列进入命中情况。"
                  : "Open policy detail from the policy name, or move into hit inspection from the hit column."}
              </div>
              <div>
                {locale === "zh"
                  ? `当前展示 ${filteredPolicies.length} / ${policies.length} 条策略`
                  : `Showing ${filteredPolicies.length} / ${policies.length} policies`}
              </div>
            </div>
          }
        />
      }
    />
  );
}
