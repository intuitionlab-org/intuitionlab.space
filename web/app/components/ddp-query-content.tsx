"use client";

import Link from "next/link";
import { usePathname, useSearchParams } from "next/navigation";
import { useEffect, useState } from "react";
import type {
  CollectionResponse,
  DdpEvent,
  DdpEventListQuery,
  DdpIncident,
  DdpIncidentListQuery
} from "../../lib/contracts";
import { loadDdpEventCollection, loadDdpIncidentCollection } from "../../lib/ddp";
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

type DdpMode = "service" | "console";

const EVENT_STATUS_OPTIONS = ["open", "investigating", "closed"] as const;
const EVENT_RISK_OPTIONS = ["high", "medium", "low"] as const;
const INCIDENT_STATUS_OPTIONS = ["new", "triaging", "resolved"] as const;
const INCIDENT_VERDICT_OPTIONS = ["unknown", "malicious", "benign"] as const;

export default function DdpQueryContent({ mode }: { mode: DdpMode }) {
  const { phase, summary } = usePlatformSummary();
  const { locale, t } = useLocale();
  const pathname = usePathname();
  const searchParams = useSearchParams();
  const currentSearchParams = toPageSearchParams(searchParams);
  const page = readPositiveIntParam(currentSearchParams, "page", 1);
  const perPage = readPositiveIntParam(currentSearchParams, "per_page", 5, [3, 5] as const);
  const status = readChoiceParam(
    currentSearchParams,
    "status",
    mode === "service" ? EVENT_STATUS_OPTIONS : INCIDENT_STATUS_OPTIONS,
    "all"
  );
  const riskLevel = readChoiceParam(currentSearchParams, "risk_level", EVENT_RISK_OPTIONS, "all");
  const verdict = readChoiceParam(currentSearchParams, "verdict", INCIDENT_VERDICT_OPTIONS, "all");

  const [eventCollection, setEventCollection] = useState<
    CollectionResponse<DdpEvent, DdpEventListQuery>
  >(() =>
    emptyCollection({
      page,
      per_page: perPage,
      sort_by: "observed_at",
      sort_dir: "desc",
      status: mode === "service" && status !== "all" ? status : undefined,
      risk_level: mode === "service" && riskLevel !== "all" ? riskLevel : undefined
    })
  );
  const [incidentCollection, setIncidentCollection] = useState<
    CollectionResponse<DdpIncident, DdpIncidentListQuery>
  >(() =>
    emptyCollection({
      page,
      per_page: perPage,
      sort_by: "created_at",
      sort_dir: "desc",
      status: mode === "console" && status !== "all" ? status : undefined,
      verdict: mode === "console" && verdict !== "all" ? verdict : undefined
    })
  );
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    let active = true;
    setLoading(true);
    if (mode === "service") {
      loadDdpEventCollection({
        page,
        per_page: perPage,
        sort_by: "observed_at",
        sort_dir: "desc",
        status: status === "all" ? undefined : status,
        risk_level: riskLevel === "all" ? undefined : riskLevel
      }).then((result) => {
        if (!active) {
          return;
        }
        setEventCollection(result);
        setLoading(false);
      });
    } else {
      loadDdpIncidentCollection({
        page,
        per_page: perPage,
        sort_by: "created_at",
        sort_dir: "desc",
        status: status === "all" ? undefined : status,
        verdict: verdict === "all" ? undefined : verdict
      }).then((result) => {
        if (!active) {
          return;
        }
        setIncidentCollection(result);
        setLoading(false);
      });
    }
    return () => {
      active = false;
    };
  }, [mode, page, perPage, riskLevel, status, verdict]);

  const collection = mode === "service" ? eventCollection : incidentCollection;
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
            <span className="pill">{t.nav.services} · DDP</span>
            <span className="pill">{t.common.api} · {summary.apiStatus}</span>
          </div>
          <h1 className="display">{t.ddp.serviceTitle}</h1>
          <p className="text-lg text-text-muted">{t.ddp.serviceDescription}</p>
        </div>

        <div className="grid gap-4 md:grid-cols-3">
          <div className="rounded-[1.25rem] border border-white/10 bg-white/5 px-5 py-4">
            <p className="text-[0.72rem] uppercase tracking-[0.16rem] text-text-muted">{t.ddp.resources}</p>
            <p className="mt-3 text-3xl font-semibold">{summary.ddpResources.length}</p>
          </div>
          <div className="rounded-[1.25rem] border border-white/10 bg-white/5 px-5 py-4">
            <p className="text-[0.72rem] uppercase tracking-[0.16rem] text-text-muted">{t.ddp.matchingEvents}</p>
            <p className="mt-3 text-3xl font-semibold">{collection.summary?.total ?? 0}</p>
          </div>
          <div className="rounded-[1.25rem] border border-white/10 bg-white/5 px-5 py-4">
            <p className="text-[0.72rem] uppercase tracking-[0.16rem] text-text-muted">{t.ddp.incidents}</p>
            <p className="mt-3 text-3xl font-semibold">{summary.ddpIncidents.length}</p>
          </div>
        </div>

        <div className="grid gap-4 lg:grid-cols-3">
          <FilterPills
            label={t.ddp.status}
            options={[
              {
                label: locale === "zh" ? "全部状态" : "all",
                href: buildSearchHref(pathname, currentSearchParams, { status: undefined, page: 1 }),
                active: status === "all"
              },
              ...EVENT_STATUS_OPTIONS.map((option) => ({
                label: translateDomainValue(locale, "ddpEventStatus", option),
                href: buildSearchHref(pathname, currentSearchParams, { status: option, page: 1 }),
                active: status === option
              }))
            ]}
          />
          <FilterPills
            label={t.ddp.risk}
            options={[
              {
                label: locale === "zh" ? "全部风险" : "all",
                href: buildSearchHref(pathname, currentSearchParams, { risk_level: undefined, page: 1 }),
                active: riskLevel === "all"
              },
              ...EVENT_RISK_OPTIONS.map((option) => ({
                label: translateDomainValue(locale, "ddpRisk", option),
                href: buildSearchHref(pathname, currentSearchParams, { risk_level: option, page: 1 }),
                active: riskLevel === option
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

        <div className="grid gap-4 lg:grid-cols-2">
          <div className="rounded-[1.25rem] border border-white/10 bg-white/5 px-5 py-4">
            <p className="text-[0.72rem] uppercase tracking-[0.16rem] text-text-muted">{t.ddp.filteredEvents}</p>
            <div className="mt-4 space-y-3">
              {eventCollection.items.map((event) => (
                <div key={event.id} className="rounded-2xl border border-white/10 bg-black/20 px-4 py-3">
                  <p className="text-sm font-medium text-text-primary">{event.title}</p>
                  <p className="mt-1 text-xs text-text-muted">
                    {translateDomainValue(locale, "ddpAttackPhase", event.attack_phase)} · {translateDomainValue(locale, "ddpRisk", event.risk_level)} · {event.source_ip}
                  </p>
                </div>
              ))}
              {(loading || phase === "loading") && eventCollection.items.length === 0 ? (
                <p className="text-sm text-text-muted">{t.ddp.loadingEvents}</p>
              ) : null}
              {!loading && eventCollection.items.length === 0 ? (
                <p className="text-sm text-text-muted">{t.ddp.noEvents}</p>
              ) : null}
            </div>
          </div>

          <div className="rounded-[1.25rem] border border-white/10 bg-white/5 px-5 py-4">
            <p className="text-[0.72rem] uppercase tracking-[0.16rem] text-text-muted">{t.ddp.incidentQueue}</p>
            <div className="mt-4 space-y-3">
              {summary.ddpIncidents.slice(0, 4).map((incident) => (
                <div key={incident.id} className="rounded-2xl border border-white/10 bg-black/20 px-4 py-3">
                  <p className="text-sm font-medium text-text-primary">{incident.title}</p>
                  <p className="mt-1 text-xs text-text-muted">
                    {translateDomainValue(locale, "ddpIncidentStatus", incident.status)} · {translateDomainValue(locale, "ddpVerdict", incident.verdict)} · {incident.asset_entry_slug}
                  </p>
                </div>
              ))}
            </div>
          </div>
        </div>

        <div className="flex flex-wrap gap-4">
          <Link href={buildSearchHref("/console/ddp", currentSearchParams, { page: 1 })} className="pill">
            {t.ddp.openConsole}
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
          <span className="pill">{t.nav.console} · DDP</span>
          <span className="pill">{t.common.api} · {summary.apiStatus}</span>
        </div>
        <h1 className="display">{t.ddp.consoleTitle}</h1>
        <p className="text-lg text-text-muted">{t.ddp.consoleDescription}</p>
      </div>

      <div className="grid gap-4 md:grid-cols-3">
        <div className="rounded-[1.25rem] border border-white/10 bg-white/5 px-5 py-4">
          <p className="text-[0.72rem] uppercase tracking-[0.16rem] text-text-muted">{t.ddp.resources}</p>
          <p className="mt-3 text-3xl font-semibold">{summary.ddpResources.length}</p>
        </div>
        <div className="rounded-[1.25rem] border border-white/10 bg-white/5 px-5 py-4">
          <p className="text-[0.72rem] uppercase tracking-[0.16rem] text-text-muted">{t.ddp.matchingEvents}</p>
          <p className="mt-3 text-3xl font-semibold">{summary.ddpEvents.length}</p>
        </div>
        <div className="rounded-[1.25rem] border border-white/10 bg-white/5 px-5 py-4">
          <p className="text-[0.72rem] uppercase tracking-[0.16rem] text-text-muted">{t.ddp.matchingIncidents}</p>
          <p className="mt-3 text-3xl font-semibold">{collection.summary?.total ?? 0}</p>
        </div>
      </div>

      <div className="grid gap-4 lg:grid-cols-3">
        <FilterPills
          label={t.ddp.status}
          options={[
            {
              label: locale === "zh" ? "全部状态" : "all",
              href: buildSearchHref(pathname, currentSearchParams, { status: undefined, page: 1 }),
              active: status === "all"
            },
            ...INCIDENT_STATUS_OPTIONS.map((option) => ({
              label: translateDomainValue(locale, "ddpIncidentStatus", option),
              href: buildSearchHref(pathname, currentSearchParams, { status: option, page: 1 }),
              active: status === option
            }))
          ]}
        />
        <FilterPills
          label={t.ddp.verdict}
          options={[
            {
              label: locale === "zh" ? "全部结论" : "all",
              href: buildSearchHref(pathname, currentSearchParams, { verdict: undefined, page: 1 }),
              active: verdict === "all"
            },
            ...INCIDENT_VERDICT_OPTIONS.map((option) => ({
              label: translateDomainValue(locale, "ddpVerdict", option),
              href: buildSearchHref(pathname, currentSearchParams, { verdict: option, page: 1 }),
              active: verdict === option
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
        {incidentCollection.items.map((incident) => (
          <div key={incident.id} className="rounded-2xl border border-white/10 bg-black/20 px-4 py-3">
            <p className="text-sm font-medium text-text-primary">{incident.title}</p>
            <p className="mt-1 text-xs text-text-muted">
              {translateDomainValue(locale, "ddpIncidentStatus", incident.status)} · {translateDomainValue(locale, "ddpVerdict", incident.verdict)} · {incident.asset_entry_slug}
            </p>
          </div>
        ))}
        {(loading || phase === "loading") && incidentCollection.items.length === 0 ? (
          <p className="text-sm text-text-muted">{t.ddp.loadingIncidents}</p>
        ) : null}
        {!loading && incidentCollection.items.length === 0 ? (
          <p className="text-sm text-text-muted">{t.ddp.noIncidents}</p>
        ) : null}
      </div>

      <Link href="/console" className="pill">
        {t.common.backToConsole}
      </Link>
    </section>
  );
}
