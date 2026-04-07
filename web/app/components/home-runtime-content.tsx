"use client";

import Link from "next/link";
import { useLocale } from "./locale-provider";
import { usePlatformSummary } from "./platform-summary-provider";
import { Badge } from "./ui/badge";
import { Button } from "./ui/button";
import { Card } from "./ui/card";

function metricValue(value: number, phase: string) {
  return phase === "loading" ? "…" : String(value);
}

export default function HomeRuntimeContent() {
  const { phase, summary } = usePlatformSummary();
  const { t } = useLocale();
  const pathNodeCount =
    phase === "loading" ? "…" : String(summary.acgConfigs.length + summary.ddpResources.length);
  const proofs = [
    { title: t.home.proofDistributedTitle, detail: t.home.proofDistributedDetail },
    { title: t.home.proofPolicyTitle, detail: t.home.proofPolicyDetail },
    { title: t.home.proofEventsTitle, detail: t.home.proofEventsDetail },
    { title: t.home.proofTraceTitle, detail: t.home.proofTraceDetail }
  ];
  const lanes = [
    {
      eyebrow: t.home.laneControlTitle,
      title: t.home.featureGatewayTitle(metricValue(summary.acgConfigs.length, phase)),
      detail: t.home.laneControlDetail
    },
    {
      eyebrow: t.home.laneTraceTitle,
      title: t.home.featureDeceptionTitle(metricValue(summary.ddpResources.length, phase)),
      detail: t.home.laneTraceDetail
    },
    {
      eyebrow: t.home.laneInsightTitle,
      title: t.home.featureInsightsTitle(metricValue(summary.insights.length, phase)),
      detail: t.home.laneInsightDetail
    }
  ];

  return (
    <div className="space-y-6">
      <Card className="space-y-10">
        <div className="grid gap-8 xl:grid-cols-[minmax(0,1.12fr)_420px] xl:items-center">
          <div className="space-y-6">
            <div className="flex flex-wrap gap-3">
              <Badge>{t.home.heroBadge}</Badge>
              <Badge variant="outline">{t.common.api} · {summary.apiStatus}</Badge>
              <Badge variant="outline">
                {t.common.summary} ·{" "}
                {phase === "loading"
                  ? t.common.loading
                  : summary.apiStatus === "ok"
                    ? t.common.live
                    : t.common.degraded}
              </Badge>
            </div>
            <div className="space-y-4">
              <h1 className="display">{t.home.heroTitle}</h1>
              <p className="text-lg text-text-muted">{t.home.heroDescription}</p>
            </div>
            <div className="flex flex-wrap gap-4">
              <Button asChild size="lg">
                <Link href="/services">{t.common.reviewServices}</Link>
              </Button>
              <Button asChild size="lg" variant="ghost">
                <Link href="/console">{t.common.openConsole}</Link>
              </Button>
            </div>
            <div className="grid gap-4 sm:grid-cols-3">
              <div className="rounded-[1.25rem] border border-white/10 bg-white/5 px-5 py-4">
                <p className="text-[0.72rem] uppercase tracking-[0.16rem] text-text-muted">
                  {t.home.proofPolicyTitle}
                </p>
                <p className="mt-3 text-3xl font-semibold">
                  {phase === "loading" ? "…" : summary.acgConfigs.length}
                </p>
              </div>
              <div className="rounded-[1.25rem] border border-white/10 bg-white/5 px-5 py-4">
                <p className="text-[0.72rem] uppercase tracking-[0.16rem] text-text-muted">
                  {t.home.proofEventsTitle}
                </p>
                <p className="mt-3 text-3xl font-semibold">
                  {phase === "loading" ? "…" : summary.ddpEvents.length + summary.ddpIncidents.length}
                </p>
              </div>
              <div className="rounded-[1.25rem] border border-white/10 bg-white/5 px-5 py-4">
                <p className="text-[0.72rem] uppercase tracking-[0.16rem] text-text-muted">
                  {t.home.latestInsight}
                </p>
                {summary.insights[0] ? (
                  <Link
                    href={`/insights#insight-${summary.insights[0].id}`}
                    className="mt-3 block text-sm font-medium text-text-primary transition-colors duration-150 hover:text-accent"
                  >
                    {summary.insights[0].title}
                  </Link>
                ) : (
                  <p className="mt-3 text-sm font-medium text-text-primary">
                    {phase === "loading" ? t.home.hydratingSummary : t.home.waitingForAnalytics}
                  </p>
                )}
              </div>
            </div>
          </div>

          <div className="home-topology">
            <div className="home-topology__card">
              <div className="home-topology__eyebrow">{t.home.fabricEdgeTitle}</div>
              <div className="home-topology__title">{pathNodeCount}</div>
              <div className="home-topology__detail">{t.home.fabricEdgeDetail(pathNodeCount)}</div>
            </div>
            <div className="home-topology__bridge" aria-hidden="true">
              <span />
            </div>
            <div className="home-topology__card home-topology__card--accent">
              <div className="home-topology__eyebrow">{t.home.fabricSpaceTitle}</div>
              <div className="home-topology__title home-topology__title--small">
                {phase === "loading" ? t.home.hydratingSummary : t.common.summary}
              </div>
              <div className="home-topology__detail">{t.home.fabricSpaceDetail}</div>
            </div>
            <div className="home-topology__bridge" aria-hidden="true">
              <span />
            </div>
            <div className="home-topology__card">
              <div className="home-topology__eyebrow">{t.home.fabricCloudTitle}</div>
              <div className="home-topology__title">{summary.apiStatus}</div>
              <div className="home-topology__detail">{t.home.fabricCloudDetail}</div>
            </div>
          </div>
        </div>

        <section className="grid gap-4 md:grid-cols-2 xl:grid-cols-4">
          {proofs.map((proof) => (
            <div key={proof.title} className="rounded-[1.25rem] border border-white/10 bg-white/5 px-5 py-5">
              <div className="text-[0.72rem] uppercase tracking-[0.16rem] text-text-muted">{proof.title}</div>
              <p className="mt-3 text-sm leading-6 text-text-primary">{proof.detail}</p>
            </div>
          ))}
        </section>
      </Card>

      <section className="grid gap-4 xl:grid-cols-3">
        {lanes.map((lane) => (
          <Card key={lane.title} className="space-y-4">
            <Badge variant="outline">{lane.eyebrow}</Badge>
            <h2 className="text-2xl font-semibold text-text-primary">{lane.title}</h2>
            <p className="text-sm leading-6 text-text-muted">{lane.detail}</p>
          </Card>
        ))}
      </section>

      <Card className="space-y-4">
        <Badge variant="outline">{t.home.continuityTitle}</Badge>
        <div className="grid gap-4 lg:grid-cols-[minmax(0,1fr)_320px] lg:items-center">
          <p className="text-base leading-7 text-text-primary">{t.home.continuityDetail}</p>
          <div className="rounded-[1.25rem] border border-white/10 bg-white/5 px-5 py-5 text-sm font-medium text-text-primary">
            {t.home.continuityPath}
          </div>
        </div>
      </Card>
    </div>
  );
}
