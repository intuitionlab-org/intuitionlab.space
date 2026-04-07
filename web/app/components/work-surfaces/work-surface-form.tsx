"use client";

import type { ReactNode } from "react";

type FormField = {
  label: string;
  hint: string;
  control: ReactNode;
};

type FormGroup = {
  title: string;
  description?: string;
  fields: FormField[];
};

type WorkSurfaceFormProps = {
  eyebrow: string;
  title: string;
  description?: string;
  groups: FormGroup[];
  actions?: ReactNode;
};

export default function WorkSurfaceForm({
  eyebrow,
  title,
  description,
  groups,
  actions
}: WorkSurfaceFormProps) {
  return (
    <section className="rounded-[1.35rem] border border-white/10 bg-white/5 px-5 py-5">
      <div>
        <div className="text-[0.72rem] uppercase tracking-[0.16rem] text-text-muted">{eyebrow}</div>
        <h3 className="mt-3 text-xl font-semibold text-text-primary">{title}</h3>
        {description ? <p className="mt-2 max-w-3xl text-sm leading-6 text-text-muted">{description}</p> : null}
      </div>

      <div className="mt-5 space-y-4">
        {groups.map((group) => (
          <section key={group.title} className="rounded-2xl border border-white/10 bg-black/20 px-4 py-4">
            <div className="text-sm font-semibold text-text-primary">{group.title}</div>
            {group.description ? <p className="mt-2 text-sm leading-6 text-text-muted">{group.description}</p> : null}

            <div className="mt-4 grid gap-4 md:grid-cols-2">
              {group.fields.map((field) => (
                <label key={`${group.title}-${field.label}`} className="space-y-2">
                  <span className="text-[0.72rem] uppercase tracking-[0.14rem] text-text-muted">{field.label}</span>
                  {field.control}
                  <span className="block text-sm text-text-muted">{field.hint}</span>
                </label>
              ))}
            </div>
          </section>
        ))}
      </div>

      {actions ? <div className="mt-5 flex flex-wrap justify-end gap-3">{actions}</div> : null}
    </section>
  );
}
