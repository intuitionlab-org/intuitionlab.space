"use client";

import { useLocale } from "./locale-provider";

interface QueryViewFallbackProps {
  description: string;
  title: string;
}

export default function QueryViewFallback({ description, title }: QueryViewFallbackProps) {
  const { locale, t } = useLocale();
  return (
    <section className="card space-y-4">
      <div className="flex flex-wrap gap-3">
        <span className="pill">{t.common.queryState}</span>
        <span className="pill">{t.common.loading}</span>
      </div>
      <h1 className="display">{title}</h1>
      <p className="text-lg text-text-muted">{description}</p>
      <div className="rounded-[1.25rem] border border-white/10 bg-white/5 px-5 py-4">
        <p className="text-sm text-text-muted">
          {locale === "zh"
            ? "正在从正式 API 加载当前筛选视图..."
            : "Loading the latest filtered view from the formal API..."}
        </p>
      </div>
    </section>
  );
}
