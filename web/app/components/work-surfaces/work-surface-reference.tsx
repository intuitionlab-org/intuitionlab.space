"use client";

type ReferenceEntry = {
  title: string;
  detail: string;
  signal: string;
};

type WorkSurfaceReferenceProps = {
  eyebrow: string;
  title: string;
  description?: string;
  entries: ReferenceEntry[];
};

export default function WorkSurfaceReference({
  eyebrow,
  title,
  description,
  entries
}: WorkSurfaceReferenceProps) {
  return (
    <section className="rounded-[1.35rem] border border-white/10 bg-white/5 px-5 py-5">
      <div>
        <div className="text-[0.72rem] uppercase tracking-[0.16rem] text-text-muted">{eyebrow}</div>
        <h3 className="mt-3 text-xl font-semibold text-text-primary">{title}</h3>
        {description ? <p className="mt-2 max-w-3xl text-sm leading-6 text-text-muted">{description}</p> : null}
      </div>

      <div className="mt-5 grid gap-3 xl:grid-cols-2">
        {entries.map((entry) => (
          <article key={`${entry.title}-${entry.signal}`} className="rounded-2xl border border-white/10 bg-black/20 px-4 py-4">
            <div className="flex items-start justify-between gap-3">
              <div className="text-sm font-semibold text-text-primary">{entry.title}</div>
              <div className="rounded-full border border-white/10 bg-white/5 px-3 py-1 text-[0.68rem] uppercase tracking-[0.12rem] text-text-muted">
                {entry.signal}
              </div>
            </div>
            <p className="mt-2 text-sm leading-6 text-text-muted">{entry.detail}</p>
          </article>
        ))}
      </div>
    </section>
  );
}
