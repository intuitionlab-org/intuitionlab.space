"use client";

import type { ReactNode } from "react";

export type WorkSurfaceTableColumn = {
  label: string;
  align?: "left" | "right";
};

export type WorkSurfaceTableRow = {
  id: string;
  cells: ReactNode[];
  emphasis?: boolean;
};

type WorkSurfaceTableProps = {
  eyebrow: string;
  title: string;
  description?: string;
  toolbar?: ReactNode;
  columns: WorkSurfaceTableColumn[];
  rows: WorkSurfaceTableRow[];
  footer?: ReactNode;
};

export default function WorkSurfaceTable({
  eyebrow,
  title,
  description,
  toolbar,
  columns,
  rows,
  footer
}: WorkSurfaceTableProps) {
  const gridTemplateColumns = [
    "minmax(0,1.4fr)",
    ...columns.slice(1).map(() => "minmax(0,0.8fr)")
  ].join(" ");

  return (
    <section className="rounded-[1.35rem] border border-white/10 bg-white/5 px-5 py-5">
      <div className="flex items-start justify-between gap-4 flex-wrap">
        <div>
          <div className="text-[0.72rem] uppercase tracking-[0.16rem] text-text-muted">{eyebrow}</div>
          <h3 className="mt-3 text-xl font-semibold text-text-primary">{title}</h3>
          {description ? <p className="mt-2 max-w-3xl text-sm leading-6 text-text-muted">{description}</p> : null}
        </div>
        {toolbar ? <div className="flex min-w-[16rem] flex-1 justify-end">{toolbar}</div> : null}
      </div>

      <div className="mt-5 overflow-hidden rounded-2xl border border-white/10 bg-white/5">
        <div
          className="grid gap-3 border-b border-white/10 px-4 py-3 text-[0.68rem] font-semibold uppercase tracking-[0.14rem] text-text-muted"
          style={{ gridTemplateColumns }}
        >
          {columns.map((column, index) => (
            <div key={`${column.label}-${index}`} className={column.align === "right" ? "text-right" : ""}>
              {column.label}
            </div>
          ))}
        </div>

        <div className="divide-y divide-white/10">
          {rows.map((row) => (
            <div
              key={row.id}
              className={`grid gap-3 px-4 py-4 text-sm ${
                row.emphasis ? "bg-[rgba(15,98,254,0.05)]" : "bg-transparent"
              }`}
              style={{ gridTemplateColumns }}
            >
              {row.cells.map((cell, index) => (
                <div key={`${row.id}-${index}`} className={columns[index]?.align === "right" ? "text-right" : ""}>
                  {cell}
                </div>
              ))}
            </div>
          ))}
        </div>
      </div>

      {footer ? <div className="mt-4">{footer}</div> : null}
    </section>
  );
}
