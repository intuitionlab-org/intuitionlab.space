"use client";

type WorkflowLane = {
  id: string;
  title: string;
  detail: string;
  status: string;
};

type WorkSurfaceWorkflowProps = {
  eyebrow: string;
  title: string;
  description?: string;
  lanes: WorkflowLane[];
};

export default function WorkSurfaceWorkflow({
  eyebrow,
  title,
  description,
  lanes
}: WorkSurfaceWorkflowProps) {
  return (
    <section className="rounded-[1.35rem] border border-white/10 bg-white/5 px-5 py-5">
      <div>
        <div className="text-[0.72rem] uppercase tracking-[0.16rem] text-text-muted">{eyebrow}</div>
        <h3 className="mt-3 text-xl font-semibold text-text-primary">{title}</h3>
        {description ? <p className="mt-2 max-w-3xl text-sm leading-6 text-text-muted">{description}</p> : null}
      </div>

      <div className="mt-5 grid gap-4 xl:grid-cols-4">
        {lanes.map((lane) => (
          <article key={lane.id} className="rounded-2xl border border-white/10 bg-black/20 px-4 py-4">
            <div className="flex items-start justify-between gap-3">
              <div className="text-sm font-semibold text-text-primary">{lane.title}</div>
              <div className="rounded-full border border-white/10 bg-white/5 px-3 py-1 text-[0.68rem] uppercase tracking-[0.12rem] text-text-muted">
                {lane.status}
              </div>
            </div>
            <p className="mt-2 text-sm leading-6 text-text-muted">{lane.detail}</p>
          </article>
        ))}
      </div>
    </section>
  );
}
