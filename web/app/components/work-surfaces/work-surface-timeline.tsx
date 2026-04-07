"use client";

type TimelineEntry = {
  id: string;
  title: string;
  detail: string;
  meta: string;
};

type WorkSurfaceTimelineProps = {
  eyebrow: string;
  title: string;
  description?: string;
  entries: TimelineEntry[];
};

export default function WorkSurfaceTimeline({
  eyebrow,
  title,
  description,
  entries
}: WorkSurfaceTimelineProps) {
  return (
    <section className="rounded-[1.35rem] border border-white/10 bg-white/5 px-5 py-5">
      <div>
        <div className="text-[0.72rem] uppercase tracking-[0.16rem] text-text-muted">{eyebrow}</div>
        <h3 className="mt-3 text-xl font-semibold text-text-primary">{title}</h3>
        {description ? <p className="mt-2 max-w-3xl text-sm leading-6 text-text-muted">{description}</p> : null}
      </div>

      <div className="mt-5 space-y-4">
        {entries.map((entry) => (
          <div key={entry.id} className="relative pl-6">
            <div className="absolute left-0 top-1.5 h-2.5 w-2.5 rounded-full bg-[rgba(15,98,254,0.35)]" />
            <div className="absolute left-[0.28rem] top-5 h-[calc(100%-0.2rem)] w-px bg-[rgba(15,23,42,0.08)] last:hidden" />
            <div className="rounded-2xl border border-white/10 bg-black/20 px-4 py-4">
              <div className="flex items-start justify-between gap-3 flex-wrap">
                <div className="text-sm font-semibold text-text-primary">{entry.title}</div>
                <div className="text-[0.72rem] uppercase tracking-[0.12rem] text-text-muted">{entry.meta}</div>
              </div>
              <p className="mt-2 text-sm leading-6 text-text-muted">{entry.detail}</p>
            </div>
          </div>
        ))}
      </div>
    </section>
  );
}
