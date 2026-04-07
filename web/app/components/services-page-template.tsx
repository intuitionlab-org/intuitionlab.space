"use client";

import type { ReactNode } from "react";

export type ServicesMetricItem = {
  label: string;
  value: string;
};

export type ServicesFeedItem = {
  title: string;
  detail: string;
};

type ServicesPageTemplateProps = {
  topGridClassName: string;
  leadEyebrow: string;
  leadTitle: string;
  leadDescription: string;
  asideEyebrow: string;
  asideTitle?: string;
  asidePoints: string[];
  metrics: ServicesMetricItem[];
  feedEyebrow: string;
  feedItems: ServicesFeedItem[];
  feedGridClassName: string;
  feedHelperText?: string;
  mainSurface?: ReactNode;
};

export default function ServicesPageTemplate({
  topGridClassName,
  leadEyebrow,
  leadTitle,
  leadDescription,
  asideEyebrow,
  asideTitle,
  asidePoints,
  metrics,
  feedEyebrow,
  feedItems,
  feedGridClassName,
  feedHelperText,
  mainSurface
}: ServicesPageTemplateProps) {
  return (
    <div className="space-y-5">
      <div className={topGridClassName}>
        <section className="rounded-[1.35rem] border border-white/10 bg-white/5 px-5 py-5">
          <div className="text-[0.72rem] uppercase tracking-[0.16rem] text-text-muted">
            {leadEyebrow}
          </div>
          <h3 className="mt-3 text-2xl font-semibold text-text-primary">{leadTitle}</h3>
          <p className="mt-3 max-w-3xl text-sm leading-7 text-text-muted">{leadDescription}</p>
        </section>

        <section className="rounded-[1.35rem] border border-white/10 bg-black/20 px-5 py-5">
          <div className="text-[0.72rem] uppercase tracking-[0.16rem] text-text-muted">
            {asideEyebrow}
          </div>
          {asideTitle ? (
            <div className="mt-3 text-lg font-semibold text-text-primary">{asideTitle}</div>
          ) : null}
          <div className="mt-3 space-y-3 text-sm leading-7 text-text-primary">
            {asidePoints.map((point) => (
              <p key={point}>{point}</p>
            ))}
          </div>
        </section>
      </div>

      {mainSurface}

      <div className="grid gap-4 md:grid-cols-2 xl:grid-cols-3">
        {metrics.map((metric) => (
          <div key={metric.label} className="rounded-[1rem] border border-white/10 bg-white/5 px-4 py-3">
            <div className="text-[0.72rem] uppercase tracking-[0.16rem] text-text-muted">{metric.label}</div>
            <div className="mt-3 text-xl font-semibold text-text-primary">{metric.value}</div>
          </div>
        ))}
      </div>

      <section className="rounded-[1.1rem] border border-white/10 bg-white/5 px-5 py-4">
        <div className="flex items-center justify-between gap-4 flex-wrap">
          <div className="text-[0.72rem] uppercase tracking-[0.16rem] text-text-muted">
            {feedEyebrow}
          </div>
          {feedHelperText ? <div className="text-sm text-text-muted">{feedHelperText}</div> : null}
        </div>
        <div className={feedGridClassName}>
          {feedItems.map((item) => (
            <div key={`${item.title}-${item.detail}`} className="rounded-2xl border border-white/10 bg-black/20 px-4 py-4">
              <div className="text-sm font-semibold text-text-primary">{item.title}</div>
              <div className="mt-2 text-sm leading-6 text-text-muted">{item.detail}</div>
            </div>
          ))}
        </div>
      </section>
    </div>
  );
}
