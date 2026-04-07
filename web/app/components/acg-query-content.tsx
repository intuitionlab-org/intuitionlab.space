"use client";

import Link from "next/link";
import { usePathname, useSearchParams } from "next/navigation";
import { useEffect, useState } from "react";
import type {
  AcgConfig,
  AcgConfigListQuery,
  AcgUpstreamListQuery,
  AcgUpstreamTarget,
  CollectionResponse
} from "../../lib/contracts";
import { loadAcgConfigCollection, loadAcgUpstreamCollection } from "../../lib/acg";
import { translateDomainValue } from "../../lib/i18n";
import {
  buildSearchHref,
  emptyCollection,
  readChoiceParam,
  readPositiveIntParam,
  toPageSearchParams
} from "../../lib/query-state";
import CollectionPager from "./collection-pager";
import FilterPills from "./filter-pills";
import { usePlatformSummary } from "./platform-summary-provider";
import { useLocale } from "./locale-provider";

type AcgMode = "service" | "console";

const CONFIG_STATUS_OPTIONS = ["ready", "draft", "disabled"] as const;
const CONFIG_SORT_OPTIONS = ["created_at", "name", "status"] as const;
const UPSTREAM_ZONE_OPTIONS = ["partner", "internal", "public_cloud"] as const;

export default function AcgQueryContent({ mode }: { mode: AcgMode }) {
  const { phase, summary } = usePlatformSummary();
  const { locale, t } = useLocale();
  const pathname = usePathname();
  const searchParams = useSearchParams();
  const currentSearchParams = toPageSearchParams(searchParams);
  const page = readPositiveIntParam(currentSearchParams, "page", 1);
  const perPage = readPositiveIntParam(currentSearchParams, "per_page", 5, [3, 5] as const);
  const status = readChoiceParam(currentSearchParams, "status", CONFIG_STATUS_OPTIONS, "all");
  const sortBy = readChoiceParam(currentSearchParams, "sort_by", CONFIG_SORT_OPTIONS, "created_at");
  const zone = readChoiceParam(currentSearchParams, "zone", UPSTREAM_ZONE_OPTIONS, "all");

  const [configCollection, setConfigCollection] = useState<
    CollectionResponse<AcgConfig, AcgConfigListQuery>
  >(() =>
    emptyCollection({
      page,
      per_page: perPage,
      sort_by: sortBy,
      sort_dir: "desc",
      status: status === "all" ? undefined : status
    })
  );
  const [upstreamCollection, setUpstreamCollection] = useState<
    CollectionResponse<AcgUpstreamTarget, AcgUpstreamListQuery>
  >(() =>
    emptyCollection({
      page,
      per_page: perPage,
      sort_by: "created_at",
      sort_dir: "desc",
      zone: zone === "all" ? undefined : zone
    })
  );
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    let active = true;
    setLoading(true);
    if (mode === "service") {
      loadAcgConfigCollection({
        page,
        per_page: perPage,
        sort_by: sortBy,
        sort_dir: "desc",
        status: status === "all" ? undefined : status
      }).then((result) => {
        if (!active) {
          return;
        }
        setConfigCollection(result);
        setLoading(false);
      });
    } else {
      loadAcgUpstreamCollection({
        page,
        per_page: perPage,
        sort_by: "created_at",
        sort_dir: "desc",
        zone: zone === "all" ? undefined : zone
      }).then((result) => {
        if (!active) {
          return;
        }
        setUpstreamCollection(result);
        setLoading(false);
      });
    }
    return () => {
      active = false;
    };
  }, [mode, page, perPage, sortBy, status, zone]);

  const collection = mode === "service" ? configCollection : upstreamCollection;
  const previousHref =
    collection.page.page > 1
      ? buildSearchHref(pathname, currentSearchParams, { page: collection.page.page - 1 })
      : undefined;
  const nextHref =
    collection.page.page < collection.page.total_pages
      ? buildSearchHref(pathname, currentSearchParams, { page: collection.page.page + 1 })
      : undefined;

  if (mode === "service") {
    return (
      <section className="card space-y-6">
        <div className="space-y-3">
          <div className="flex flex-wrap gap-3">
            <span className="pill">{t.nav.services} · ACG</span>
            <span className="pill">{t.common.api} · {summary.apiStatus}</span>
          </div>
          <h1 className="display">{t.acg.serviceTitle}</h1>
          <p className="text-lg text-text-muted">{t.acg.serviceDescription}</p>
        </div>

        <div className="grid gap-4 md:grid-cols-3">
          <div className="rounded-[1.25rem] border border-white/10 bg-white/5 px-5 py-4">
            <p className="text-[0.72rem] uppercase tracking-[0.16rem] text-text-muted">{t.acg.matchingConfigs}</p>
            <p className="mt-3 text-3xl font-semibold">{collection.summary?.total ?? 0}</p>
          </div>
          <div className="rounded-[1.25rem] border border-white/10 bg-white/5 px-5 py-4">
            <p className="text-[0.72rem] uppercase tracking-[0.16rem] text-text-muted">{t.acg.upstreams}</p>
            <p className="mt-3 text-3xl font-semibold">{summary.acgUpstreams.length}</p>
          </div>
          <div className="rounded-[1.25rem] border border-white/10 bg-white/5 px-5 py-4">
            <p className="text-[0.72rem] uppercase tracking-[0.16rem] text-text-muted">{t.acg.activeFilter}</p>
            <p className="mt-3 text-sm font-medium text-text-primary">
              {status === "all" ? t.acg.allStatuses : translateDomainValue(locale, "acgStatus", status)}
            </p>
          </div>
        </div>

        <div className="grid gap-4 lg:grid-cols-3">
          <FilterPills
            label={t.acg.status}
            options={[
              {
                label: t.acg.allStatuses,
                href: buildSearchHref(pathname, currentSearchParams, { status: undefined, page: 1 }),
                active: status === "all"
              },
              ...CONFIG_STATUS_OPTIONS.map((option) => ({
                label: translateDomainValue(locale, "acgStatus", option),
                href: buildSearchHref(pathname, currentSearchParams, { status: option, page: 1 }),
                active: status === option
              }))
            ]}
          />
          <FilterPills
            label={t.insights.sortField}
            options={CONFIG_SORT_OPTIONS.map((option) => ({
              label: translateDomainValue(locale, "sortField", option),
              href: buildSearchHref(pathname, currentSearchParams, { sort_by: option, page: 1 }),
              active: sortBy === option
            }))}
          />
          <FilterPills
            label={t.common.pageSize}
            options={[3, 5].map((option) => ({
              label: locale === "zh" ? `${option} 条/页` : `${option} per page`,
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

        <div className="grid gap-4 lg:grid-cols-2">
          <div className="rounded-[1.25rem] border border-white/10 bg-white/5 px-5 py-4">
            <p className="text-[0.72rem] uppercase tracking-[0.16rem] text-text-muted">{t.acg.filteredConfigs}</p>
            <div className="mt-4 space-y-3">
              {configCollection.items.map((config) => (
                <div key={config.id} className="rounded-2xl border border-white/10 bg-black/20 px-4 py-3">
                  <p className="text-sm font-medium text-text-primary">{config.name}</p>
                  <p className="mt-1 text-xs text-text-muted">
                    {config.host} · {translateDomainValue(locale, "acgEnvironment", config.environment)} · {translateDomainValue(locale, "acgStatus", config.status)}
                  </p>
                </div>
              ))}
              {(loading || phase === "loading") && configCollection.items.length === 0 ? (
                <p className="text-sm text-text-muted">{locale === "zh" ? "正在加载网关配置..." : "Loading gateway configs..."}</p>
              ) : null}
              {!loading && configCollection.items.length === 0 ? (
                <p className="text-sm text-text-muted">{t.acg.noGatewayConfigs}</p>
              ) : null}
            </div>
          </div>

          <div className="rounded-[1.25rem] border border-white/10 bg-white/5 px-5 py-4">
            <p className="text-[0.72rem] uppercase tracking-[0.16rem] text-text-muted">{t.acg.upstreamTargets}</p>
            <div className="mt-4 space-y-3">
              {summary.acgUpstreams.slice(0, 4).map((upstream) => (
                <div key={upstream.id} className="rounded-2xl border border-white/10 bg-black/20 px-4 py-3">
                  <p className="text-sm font-medium text-text-primary">{upstream.name}</p>
                  <p className="mt-1 text-xs text-text-muted">
                    {translateDomainValue(locale, "acgZone", upstream.zone)} · {upstream.base_url}
                  </p>
                </div>
              ))}
            </div>
          </div>
        </div>

        <div className="flex flex-wrap gap-4">
          <Link href={buildSearchHref("/console/acg", currentSearchParams, { page: 1 })} className="pill">
            {t.acg.openConsole}
          </Link>
          <Link href="/services" className="pill">
            {t.common.backToServices}
          </Link>
        </div>
      </section>
    );
  }

  return (
    <section className="card space-y-6">
      <div className="space-y-3">
        <div className="flex flex-wrap gap-3">
          <span className="pill">{t.nav.console} · ACG</span>
          <span className="pill">{t.common.api} · {summary.apiStatus}</span>
        </div>
        <h1 className="display">{t.acg.consoleTitle}</h1>
        <p className="text-lg text-text-muted">{t.acg.consoleDescription}</p>
      </div>

      <div className="grid gap-4 md:grid-cols-2">
        <div className="rounded-[1.25rem] border border-white/10 bg-white/5 px-5 py-4">
          <p className="text-[0.72rem] uppercase tracking-[0.16rem] text-text-muted">{t.acg.latestConfig}</p>
          <p className="mt-3 text-xl font-semibold text-text-primary">
            {summary.acgConfigs[0]?.name ?? "no gateway config yet"}
          </p>
          <p className="mt-2 text-sm text-text-muted">
            {summary.acgConfigs[0]
              ? `${summary.acgConfigs[0].host} · ${translateDomainValue(locale, "acgStatus", summary.acgConfigs[0].status)}`
              : t.acg.noGatewayConfigYet}
          </p>
        </div>
        <div className="rounded-[1.25rem] border border-white/10 bg-white/5 px-5 py-4">
          <p className="text-[0.72rem] uppercase tracking-[0.16rem] text-text-muted">{t.acg.matchingUpstreams}</p>
          <p className="mt-3 text-xl font-semibold text-text-primary">{collection.summary?.total ?? 0}</p>
          <p className="mt-2 text-sm text-text-muted">{zone === "all" ? t.acg.allZones : `${translateDomainValue(locale, "acgZone", zone)} ${t.acg.zone}`}</p>
        </div>
      </div>

      <div className="grid gap-4 lg:grid-cols-2">
        <FilterPills
          label={t.acg.zone}
          options={[
            {
              label: t.acg.allZones,
              href: buildSearchHref(pathname, currentSearchParams, { zone: undefined, page: 1 }),
              active: zone === "all"
            },
            ...UPSTREAM_ZONE_OPTIONS.map((option) => ({
              label: translateDomainValue(locale, "acgZone", option),
              href: buildSearchHref(pathname, currentSearchParams, { zone: option, page: 1 }),
              active: zone === option
            }))
          ]}
        />
        <FilterPills
          label={t.common.pageSize}
          options={[3, 5].map((option) => ({
            label: locale === "zh" ? `${option} 条/页` : `${option} per page`,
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
        {upstreamCollection.items.map((upstream) => (
          <div key={upstream.id} className="rounded-2xl border border-white/10 bg-black/20 px-4 py-3">
            <p className="text-sm font-medium text-text-primary">{upstream.name}</p>
            <p className="mt-1 text-xs text-text-muted">
              {translateDomainValue(locale, "acgZone", upstream.zone)} · {upstream.base_url}
            </p>
          </div>
        ))}
        {(loading || phase === "loading") && upstreamCollection.items.length === 0 ? (
          <p className="text-sm text-text-muted">{locale === "zh" ? "正在加载上游目标..." : "Loading upstream targets..."}</p>
        ) : null}
        {!loading && upstreamCollection.items.length === 0 ? (
          <p className="text-sm text-text-muted">{t.acg.noUpstreams}</p>
        ) : null}
      </div>

      <Link href="/console" className="pill">
        {t.common.backToConsole}
      </Link>
    </section>
  );
}
