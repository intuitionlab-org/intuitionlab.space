"use client";

import Link from "next/link";
import { useLocale } from "./components/locale-provider";

export default function NotFound() {
  const { t } = useLocale();

  return (
    <section className="card space-y-6">
      <div className="space-y-3">
        <div className="flex flex-wrap gap-3">
          <span className="pill">404</span>
          <span className="pill">{t.notFound.routeNotFound}</span>
        </div>
        <h1 className="display">{t.notFound.title}</h1>
        <p className="text-lg text-text-muted">{t.notFound.subtitle}</p>
      </div>

      <div className="flex flex-wrap gap-4">
        <Link href="/" className="pill">
          {t.notFound.goHome}
        </Link>
        <Link href="/services" className="pill">
          {t.notFound.browseServices}
        </Link>
        <Link href="/insights" className="pill">
          {t.notFound.browseInsights}
        </Link>
        <Link href="/console" className="pill">
          {t.notFound.openConsole}
        </Link>
      </div>
    </section>
  );
}
