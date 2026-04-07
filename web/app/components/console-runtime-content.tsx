"use client";

import ConsolePanel from "./console-panel";
import { useLocale } from "./locale-provider";
import { Badge } from "./ui/badge";
import { usePlatformSummary } from "./platform-summary-provider";

export default function ConsoleRuntimeContent() {
  const { phase, summary } = usePlatformSummary();
  const { locale, t } = useLocale();
  const panels = [
    {
      title: t.consoleIndex.gatewayPosture,
      summary: t.consoleIndex.gatewayPostureSummary,
      value:
        phase === "loading"
          ? "…"
          : locale === "zh"
            ? `${summary.acgConfigs.length} 个配置 / ${summary.acgUpstreams.length} 个上游`
            : `${summary.acgConfigs.length} configs / ${summary.acgUpstreams.length} upstreams`,
      footer: summary.acgConfigs[0]?.name ?? (phase === "loading" ? t.servicesIndex.hydrating : t.acg.noGatewayConfigYet),
      href: "/console/acg"
    },
    {
      title: t.consoleIndex.deceptionQueue,
      summary: t.consoleIndex.deceptionQueueSummary,
      value:
        phase === "loading"
          ? "…"
          : locale === "zh"
            ? `${summary.ddpResources.length} 个资源 / ${summary.ddpIncidents.length} 个事件单`
            : `${summary.ddpResources.length} resources / ${summary.ddpIncidents.length} incidents`,
      footer: summary.ddpEvents[0]?.title ?? (phase === "loading" ? t.servicesIndex.hydrating : t.consoleIndex.noEventYet),
      href: "/console/ddp"
    },
    {
      title: t.consoleIndex.insightExport,
      summary: t.consoleIndex.insightExportSummary,
      value: phase === "loading" ? "…" : locale === "zh" ? `${summary.insights.length} 条报告` : `${summary.insights.length} reports`,
      footer: summary.insights[0]?.date ?? (phase === "loading" ? t.servicesIndex.hydrating : t.consoleIndex.syncPending),
      href: "/console/insights"
    }
  ];

  return (
    <section className="card space-y-6">
      <div className="space-y-3">
        <Badge>{t.consoleIndex.badge(phase)}</Badge>
        <h2 className="text-lg">{t.consoleIndex.title}</h2>
        <p className="text-sm text-text-muted">{t.consoleIndex.subtitle}</p>
      </div>
      <div className="console-grid">
        {panels.map((panel) => (
          <ConsolePanel key={panel.title} {...panel} />
        ))}
      </div>
      <div className="grid gap-4 lg:grid-cols-2">
        <div className="rounded-[1.25rem] border border-white/10 bg-white/5 px-5 py-4">
          <p className="text-[0.72rem] uppercase tracking-[0.16rem] text-text-muted">{t.consoleIndex.recentInsights}</p>
          <div className="mt-4 space-y-3">
            {summary.insights.slice(0, 3).map((insight) => (
              <div key={insight.id} className="rounded-2xl border border-white/10 bg-black/20 px-4 py-3">
                <p className="text-sm font-medium text-text-primary">{insight.title}</p>
                <p className="mt-1 text-xs uppercase tracking-[0.14rem] text-text-muted">{insight.date}</p>
              </div>
            ))}
            {phase === "loading" && summary.insights.length === 0 ? (
              <p className="text-sm text-text-muted">{t.consoleIndex.hydratingInsights}</p>
            ) : null}
            {phase !== "loading" && summary.insights.length === 0 ? (
              <p className="text-sm text-text-muted">{t.consoleIndex.noInsightRecords}</p>
            ) : null}
          </div>
        </div>
        <div className="rounded-[1.25rem] border border-white/10 bg-white/5 px-5 py-4">
          <p className="text-[0.72rem] uppercase tracking-[0.16rem] text-text-muted">{t.consoleIndex.latestDeceptionEvents}</p>
          <div className="mt-4 space-y-3">
            {summary.ddpEvents.slice(0, 3).map((event) => (
              <div key={event.id} className="rounded-2xl border border-white/10 bg-black/20 px-4 py-3">
                <p className="text-sm font-medium text-text-primary">{event.title}</p>
                <p className="mt-1 text-xs text-text-muted">
                  {event.attack_phase} · {event.risk_level} · {event.source_ip}
                </p>
              </div>
            ))}
            {phase === "loading" && summary.ddpEvents.length === 0 ? (
              <p className="text-sm text-text-muted">{t.consoleIndex.hydratingEvents}</p>
            ) : null}
            {phase !== "loading" && summary.ddpEvents.length === 0 ? (
              <p className="text-sm text-text-muted">{t.ddp.noEvents}</p>
            ) : null}
          </div>
        </div>
      </div>
    </section>
  );
}
