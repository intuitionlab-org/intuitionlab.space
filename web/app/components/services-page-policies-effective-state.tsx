"use client";

import ServicesPageTemplate, {
  type ServicesFeedItem,
  type ServicesMetricItem
} from "./services-page-template";
import { getEffectiveStateSamples } from "./services-page-samples";
import WorkSurfaceDetail from "./work-surfaces/work-surface-detail";

type PoliciesEffectiveStateProps = {
  locale: "en" | "zh";
  metrics: ServicesMetricItem[];
  feed: ServicesFeedItem[];
};

export default function ServicesPagePoliciesEffectiveState({
  locale,
  metrics,
  feed
}: PoliciesEffectiveStateProps) {
  const facts = getEffectiveStateSamples(locale);

  return (
    <div className="space-y-5">
      <ServicesPageTemplate
        topGridClassName="grid gap-4 xl:grid-cols-[minmax(0,1.15fr)_minmax(0,0.95fr)]"
        leadEyebrow={locale === "zh" ? "当前生效态工作面" : "Effective state workspace"}
        leadTitle={
          locale === "zh"
            ? "把当前真正生效的策略状态稳定呈现出来"
            : "Stabilize what policy is truly in force right now"
        }
        leadDescription={
          locale === "zh"
            ? "这个页面后续应帮助操作者回答一个直接问题：当前 live 状态到底是什么，而不是最近发布了什么。"
            : "This page should answer a direct operator question: what the live state is, not just what was recently published."
        }
        asideEyebrow={locale === "zh" ? "详情重点" : "Detail focus"}
        asidePoints={[
          locale === "zh" ? "先看 live 版本，再看传播确认。" : "Read the live version first, then check propagation confirmation.",
          locale === "zh" ? "不要把当前生效态和发布历史混在一起。" : "Do not confuse effective state with release history.",
          locale === "zh" ? "任何例外路径都应保持可见。" : "Any exception path should remain visible."
        ]}
        metrics={metrics}
        feedEyebrow={locale === "zh" ? "相关上下文" : "Related context"}
        feedItems={feed}
        feedGridClassName="mt-4 grid gap-3 xl:grid-cols-4"
      />

      <WorkSurfaceDetail
        eyebrow={locale === "zh" ? "当前生效态" : "Effective state"}
        title={locale === "zh" ? "Effective state" : "Effective state"}
        description={
          locale === "zh"
            ? "这里后续应承接 live 版本、传播确认、例外路径和回退状态。"
            : "This surface should later host live version, propagation confirmation, exception paths, and fallback state."
        }
        facts={facts}
      />
    </div>
  );
}
