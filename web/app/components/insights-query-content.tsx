"use client";

import Link from "next/link";
import { usePathname, useSearchParams } from "next/navigation";
import { useEffect, useState } from "react";
import type {
  CollectionResponse,
  InsightDetail,
  InsightPreview,
  InsightsListQuery
} from "../../lib/contracts";
import { translateDomainValue } from "../../lib/i18n";
import { loadInsight, loadInsightCollection } from "../../lib/insights";
import {
  buildSearchHref,
  emptyCollection,
  readChoiceParam,
  readPositiveIntParam,
  toPageSearchParams
} from "../../lib/query-state";
import CollectionPager from "./collection-pager";
import FilterPills from "./filter-pills";
import { useLocale } from "./locale-provider";
import { usePlatformSummary } from "./platform-summary-provider";

type InsightsMode = "index" | "service" | "console";

const SORT_OPTIONS = ["date", "title"] as const;

function perPageOptionsForMode(mode: InsightsMode) {
  if (mode === "index") {
    return [3, 6, 9] as const;
  }
  if (mode === "service") {
    return [3, 5] as const;
  }
  return [4, 6] as const;
}

function defaultPerPageForMode(mode: InsightsMode) {
  if (mode === "index") {
    return 6;
  }
  if (mode === "service") {
    return 5;
  }
  return 6;
}

export default function InsightsQueryContent({ mode }: { mode: InsightsMode }) {
  const { phase, summary } = usePlatformSummary();
  const { locale, t } = useLocale();
  const pathname = usePathname();
  const searchParams = useSearchParams();
  const currentSearchParams = toPageSearchParams(searchParams);
  const perPageOptions = perPageOptionsForMode(mode);
  const page = readPositiveIntParam(currentSearchParams, "page", 1);
  const perPage = readPositiveIntParam(
    currentSearchParams,
    "per_page",
    defaultPerPageForMode(mode),
    perPageOptions
  );
  const sortBy = readChoiceParam(currentSearchParams, "sort_by", SORT_OPTIONS, "date");
  const query: InsightsListQuery = {
    page,
    per_page: perPage,
    sort_by: sortBy,
    sort_dir: "desc"
  };

  const [collection, setCollection] = useState<CollectionResponse<InsightPreview, InsightsListQuery>>(
    () => emptyCollection(query)
  );
  const [details, setDetails] = useState<InsightDetail[]>([]);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    let active = true;
    setLoading(true);
    loadInsightCollection({
      page,
      per_page: perPage,
      sort_by: sortBy,
      sort_dir: "desc"
    }).then((result) => {
      if (!active) {
        return;
      }
      setCollection(result);
      setLoading(false);
    });
    return () => {
      active = false;
    };
  }, [page, perPage, sortBy]);

  useEffect(() => {
    if (mode !== "index") {
      setDetails([]);
      return;
    }
    let active = true;
    if (collection.items.length === 0) {
      setDetails([]);
      return;
    }
    Promise.all(collection.items.map((insight) => loadInsight(insight.id))).then((result) => {
      if (!active) {
        return;
      }
      setDetails(result.filter((insight): insight is InsightDetail => Boolean(insight)));
    });
    return () => {
      active = false;
    };
  }, [collection.items, mode]);

  const totalInsights = collection.summary?.total ?? 0;
  const previousHref =
    collection.page.page > 1
      ? buildSearchHref(pathname, currentSearchParams, { page: collection.page.page - 1 })
      : undefined;
  const nextHref =
    collection.page.page < collection.page.total_pages
      ? buildSearchHref(pathname, currentSearchParams, { page: collection.page.page + 1 })
      : undefined;

  if (mode === "index") {
    return (
      <section className="card space-y-6">
        <div className="space-y-3">
          <div className="flex flex-wrap gap-3">
            <span className="pill">{t.home.insights} · {t.nav.insights}</span>
            <span className="pill">{t.common.api} · {summary.apiStatus}</span>
          </div>
          <h1 className="display">{t.insights.indexTitle}</h1>
          <p className="text-lg text-text-muted">{t.insights.indexDescription}</p>
        </div>

        <div className="grid gap-4 md:grid-cols-3">
          <div className="rounded-[1.25rem] border border-white/10 bg-white/5 px-5 py-4">
            <p className="text-[0.72rem] uppercase tracking-[0.16rem] text-text-muted">{t.insights.matchingRecords}</p>
            <p className="mt-3 text-3xl font-semibold">{totalInsights}</p>
          </div>
          <div className="rounded-[1.25rem] border border-white/10 bg-white/5 px-5 py-4">
            <p className="text-[0.72rem] uppercase tracking-[0.16rem] text-text-muted">{t.insights.currentPage}</p>
            <p className="mt-3 text-3xl font-semibold">{collection.items.length}</p>
          </div>
          <div className="rounded-[1.25rem] border border-white/10 bg-white/5 px-5 py-4">
            <p className="text-[0.72rem] uppercase tracking-[0.16rem] text-text-muted">{t.common.activeSort}</p>
            <p className="mt-3 text-sm font-medium text-text-primary">{translateDomainValue(locale, "sortField", sortBy)} · desc</p>
          </div>
        </div>

        <div className="grid gap-4 lg:grid-cols-2">
          <FilterPills
            label={t.insights.sortField}
            options={SORT_OPTIONS.map((option) => ({
              label: translateDomainValue(locale, "sortField", option),
              href: buildSearchHref(pathname, currentSearchParams, { sort_by: option, page: 1 }),
              active: sortBy === option
            }))}
          />
          <FilterPills
            label={t.common.pageSize}
            options={perPageOptions.map((option) => ({
              label: `${option} per page`,
              href: buildSearchHref(pathname, currentSearchParams, { per_page: option, page: 1 }),
              active: perPage === option
            }))}
          />
        </div>

        <CollectionPager
          currentPage={collection.page.page}
          nextHref={nextHref}
          previousHref={previousHref}
          totalItems={collection.page.total_items}
          totalPages={collection.page.total_pages}
        />

        <div className="space-y-3">
          {collection.items.map((insight) => (
            <Link
              key={insight.id}
              href={`${buildSearchHref(pathname, currentSearchParams, {})}#insight-${insight.id}`}
              className="block rounded-2xl border border-white/10 bg-black/20 px-4 py-4 transition-transform duration-150 hover:-translate-y-1"
            >
              <p className="text-sm font-medium text-text-primary">{insight.title}</p>
              <p className="mt-2 text-xs uppercase tracking-[0.14rem] text-text-muted">{insight.date}</p>
            </Link>
          ))}
          {(loading || phase === "loading") && collection.items.length === 0 ? (
            <p className="text-sm text-text-muted">{t.insights.loadingRecords}</p>
          ) : null}
          {!loading && collection.items.length === 0 ? (
            <p className="text-sm text-text-muted">{t.insights.noRecords}</p>
          ) : null}
        </div>

        <div className="space-y-4">
          {details.map((insight) => (
            <article
              key={insight.id}
              id={`insight-${insight.id}`}
              className="rounded-[1.25rem] border border-white/10 bg-white/5 px-6 py-6"
            >
              <div className="space-y-2">
                <div className="flex flex-wrap gap-3">
                  <span className="pill">{t.nav.insights}</span>
                  <span className="pill">{insight.date}</span>
                </div>
                <h2 className="text-2xl font-semibold text-text-primary">{insight.title}</h2>
                {insight.subtitle ? (
                  <p className="text-base text-text-muted">{insight.subtitle}</p>
                ) : null}
              </div>
              <div className="mt-6 space-y-4 text-base leading-8 text-text-primary/90">
                {insight.body.split("\n").filter(Boolean).map((paragraph, index) => (
                  <p key={`${insight.id}-${index}`}>{paragraph}</p>
                ))}
              </div>
            </article>
          ))}
        </div>
      </section>
    );
  }

  const sharedContextValue =
    mode === "service"
      ? summary.acgConfigs.length + summary.ddpIncidents.length
      : summary.ddpIncidents.length;
  const ctaHref = mode === "service" ? "/console" : "/insights";
  const backHref = mode === "service" ? "/services" : "/console";

  return (
    <section className="card space-y-6">
      <div className="space-y-3">
        <div className="flex flex-wrap gap-3">
            <span className="pill">{mode === "service" ? `${t.nav.services} · ${t.nav.insights}` : `${t.nav.console} · ${t.nav.insights}`}</span>
            <span className="pill">{t.common.api} · {summary.apiStatus}</span>
          </div>
        <h1 className="display">{t.insights.title}</h1>
        <p className="text-lg text-text-muted">
          {mode === "service" ? t.insights.serviceDescription : t.insights.consoleDescription}
        </p>
      </div>

      <div className="grid gap-4 md:grid-cols-3">
        <div className="rounded-[1.25rem] border border-white/10 bg-white/5 px-5 py-4">
            <p className="text-[0.72rem] uppercase tracking-[0.16rem] text-text-muted">{t.insights.matchingRecords}</p>
          <p className="mt-3 text-3xl font-semibold">{totalInsights}</p>
        </div>
        <div className="rounded-[1.25rem] border border-white/10 bg-white/5 px-5 py-4">
            <p className="text-[0.72rem] uppercase tracking-[0.16rem] text-text-muted">{t.insights.currentPage}</p>
          <p className="mt-3 text-3xl font-semibold">{collection.items.length}</p>
        </div>
        <div className="rounded-[1.25rem] border border-white/10 bg-white/5 px-5 py-4">
            <p className="text-[0.72rem] uppercase tracking-[0.16rem] text-text-muted">
              {mode === "service" ? t.insights.serviceSharedContext : t.insights.relatedIncidents}
            </p>
          <p className="mt-3 text-3xl font-semibold">{sharedContextValue}</p>
        </div>
      </div>

      <div className="grid gap-4 lg:grid-cols-2">
        <FilterPills
          label={t.insights.sortField}
          options={SORT_OPTIONS.map((option) => ({
            label: translateDomainValue(locale, "sortField", option),
            href: buildSearchHref(pathname, currentSearchParams, { sort_by: option, page: 1 }),
            active: sortBy === option
          }))}
        />
        <FilterPills
          label={t.common.pageSize}
          options={perPageOptions.map((option) => ({
              label: `${option} per page`,
            href: buildSearchHref(pathname, currentSearchParams, { per_page: option, page: 1 }),
            active: perPage === option
          }))}
        />
      </div>

      <CollectionPager
        currentPage={collection.page.page}
        nextHref={nextHref}
        previousHref={previousHref}
        totalItems={collection.page.total_items}
        totalPages={collection.page.total_pages}
      />

      <div className="space-y-3">
        {collection.items.map((insight) => (
          <Link
            key={insight.id}
            href={`${buildSearchHref("/insights", currentSearchParams, {
              page: collection.page.page,
              per_page: collection.page.per_page,
              sort_by: sortBy,
              sort_dir: "desc"
            })}#insight-${insight.id}`}
            className="block rounded-2xl border border-white/10 bg-black/20 px-4 py-3 transition-transform duration-150 hover:-translate-y-1"
          >
            <p className="text-sm font-medium text-text-primary">{insight.title}</p>
            <p className="mt-1 text-xs uppercase tracking-[0.14rem] text-text-muted">{insight.date}</p>
          </Link>
        ))}
        {(loading || phase === "loading") && collection.items.length === 0 ? (
          <p className="text-sm text-text-muted">{t.insights.loadingRecords}</p>
        ) : null}
        {!loading && collection.items.length === 0 ? (
          <p className="text-sm text-text-muted">{t.insights.noRecords}</p>
        ) : null}
      </div>

      <div className="flex flex-wrap gap-4">
        <Link href={ctaHref} className="pill">
          {mode === "service" ? t.insights.openConsole : t.common.openInsightsIndex}
        </Link>
        <Link href={backHref} className="pill">
          {mode === "service" ? t.common.backToServices : t.common.backToConsole}
        </Link>
      </div>
    </section>
  );
}
