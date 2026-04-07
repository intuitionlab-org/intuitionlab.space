"use client";

type DetailFact = {
  label: string;
  value: string;
  note: string;
};

type WorkSurfaceDetailProps = {
  eyebrow: string;
  title: string;
  description?: string;
  facts: DetailFact[];
};

export default function WorkSurfaceDetail({
  eyebrow,
  title,
  description,
  facts
}: WorkSurfaceDetailProps) {
  return (
    <section className="rounded-[1.35rem] border border-white/10 bg-white/5 px-5 py-5">
      <div>
        <div className="text-[0.72rem] uppercase tracking-[0.16rem] text-text-muted">{eyebrow}</div>
        <h3 className="mt-3 text-xl font-semibold text-text-primary">{title}</h3>
        {description ? <p className="mt-2 max-w-3xl text-sm leading-6 text-text-muted">{description}</p> : null}
      </div>

      <div className="mt-5 grid gap-4 md:grid-cols-2 xl:grid-cols-3">
        {facts.map((fact) => (
          <div key={fact.label} className="rounded-2xl border border-white/10 bg-black/20 px-4 py-4">
            <div className="text-[0.68rem] uppercase tracking-[0.12rem] text-text-muted">{fact.label}</div>
            <div className="mt-3 text-lg font-semibold text-text-primary">{fact.value}</div>
            <p className="mt-2 text-sm leading-6 text-text-muted">{fact.note}</p>
          </div>
        ))}
      </div>
    </section>
  );
}
