"use client";

import type { ReactNode } from "react";

type QueueItem = {
  id: string;
  title: string;
  detail: string;
  priority: string;
  owner: string;
  nextStep: string;
};

type WorkSurfaceQueueProps = {
  eyebrow: string;
  title: string;
  description?: string;
  items: QueueItem[];
  toolbar?: ReactNode;
  ownerLabel?: string;
  nextStepLabel?: string;
  idLabel?: string;
};

export default function WorkSurfaceQueue({
  eyebrow,
  title,
  description,
  items,
  toolbar,
  ownerLabel = "Owner",
  nextStepLabel = "Next step",
  idLabel = "Queue id"
}: WorkSurfaceQueueProps) {
  return (
    <section className="rounded-[1.35rem] border border-white/10 bg-white/5 px-5 py-5">
      <div className="flex items-start justify-between gap-4 flex-wrap">
        <div>
          <div className="text-[0.72rem] uppercase tracking-[0.16rem] text-text-muted">{eyebrow}</div>
          <h3 className="mt-3 text-xl font-semibold text-text-primary">{title}</h3>
          {description ? <p className="mt-2 max-w-3xl text-sm leading-6 text-text-muted">{description}</p> : null}
        </div>
        {toolbar ? <div className="flex items-center gap-2">{toolbar}</div> : null}
      </div>

      <div className="mt-5 space-y-3">
        {items.map((item) => (
          <article key={item.id} className="rounded-2xl border border-white/10 bg-black/20 px-4 py-4">
            <div className="flex items-start justify-between gap-3">
              <div className="text-sm font-semibold text-text-primary">{item.title}</div>
              <div className="rounded-full border border-white/10 bg-white/5 px-3 py-1 text-[0.68rem] uppercase tracking-[0.12rem] text-text-muted">
                {item.priority}
              </div>
            </div>
            <p className="mt-2 text-sm leading-6 text-text-muted">{item.detail}</p>
            <div className="mt-4 grid gap-3 md:grid-cols-2 xl:grid-cols-3 text-sm">
              <div>
                <div className="text-[0.68rem] uppercase tracking-[0.12rem] text-text-muted">{ownerLabel}</div>
                <div className="mt-1 font-medium text-text-primary">{item.owner}</div>
              </div>
              <div>
                <div className="text-[0.68rem] uppercase tracking-[0.12rem] text-text-muted">{nextStepLabel}</div>
                <div className="mt-1 font-medium text-text-primary">{item.nextStep}</div>
              </div>
              <div>
                <div className="text-[0.68rem] uppercase tracking-[0.12rem] text-text-muted">{idLabel}</div>
                <div className="mt-1 font-mono text-text-muted">{item.id}</div>
              </div>
            </div>
          </article>
        ))}
      </div>
    </section>
  );
}
