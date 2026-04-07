"use client";

import Link from "next/link";
import Content from "./layout/app/content";
import PageBody from "./layout/app/page-body";
import PageHeader from "./layout/app/page-header";
import ServicesPagePoliciesExposure from "./services-page-policies-exposure";
import ServicesPageTemplate, {
  type ServicesFeedItem,
  type ServicesMetricItem
} from "./services-page-template";
import { getServicesPageTemplateCopy } from "./services-page-template-copy";
import { Button } from "./ui/button";
import ServicesPageEventsLive from "./services-page-events-live";
import ServicesPageEventsPriorityQueue from "./services-page-events-priority-queue";
import ServicesPageEventsTriage from "./services-page-events-triage";
import ServicesPageKnowledgeModel from "./services-page-knowledge-model";
import ServicesPageKnowledgePlaybooks from "./services-page-knowledge-playbooks";
import ServicesPageLogsAudit from "./services-page-logs-audit";
import ServicesPageOverviewCurrentState from "./services-page-overview-current-state";
import ServicesPagePoliciesEffectiveState from "./services-page-policies-effective-state";
import ServicesPageSettingsNode from "./services-page-settings-node";
import ServicesPageSettingsRuntimeParameters from "./services-page-settings-runtime-parameters";
import ServicesPagePoliciesPublishHistory from "./services-page-policies-publish-history";
import type { CapabilityDefinition } from "./services-workspace-config";
import { getCapabilityItems, type SectionItem } from "./services-workspace/types";

type WorkspacePanelProps = {
  activeCapability: CapabilityDefinition | null;
  activeSection: SectionItem | null;
  capabilities: CapabilityDefinition[];
  contentTitle: string;
  currentCapability: string;
  drawerHint: string;
  drawerTitle: string;
  emptyState: string;
  locale: "en" | "zh";
  metrics: ServicesMetricItem[];
  feed: ServicesFeedItem[];
  quickActions: string;
  onCapabilityOpen: (capabilityId: string, firstSectionId: string) => void;
};

export default function ServicesWorkspacePanel({
  activeCapability,
  activeSection,
  capabilities,
  contentTitle,
  currentCapability,
  drawerHint,
  drawerTitle,
  emptyState,
  locale,
  metrics,
  feed,
  onCapabilityOpen
}: WorkspacePanelProps) {
  const specializedKey = activeCapability && activeSection ? `${activeCapability.id}/${activeSection.id}` : null;
  const genericCopy = activeSection
    ? getServicesPageTemplateCopy(locale, activeSection.pageType, activeSection.workSurfaceType)
    : null;

  const specializedContent =
    specializedKey === "overview/current-state" ? (
      <ServicesPageOverviewCurrentState locale={locale} metrics={metrics} feed={feed} />
    ) : specializedKey === "policies/exposure-policies" ? (
      <ServicesPagePoliciesExposure locale={locale} metrics={metrics} feed={feed} />
    ) : specializedKey === "events/live-events" ? (
      <ServicesPageEventsLive locale={locale} metrics={metrics} feed={feed} />
    ) : specializedKey === "events/priority-queue" ? (
      <ServicesPageEventsPriorityQueue locale={locale} metrics={metrics} feed={feed} />
    ) : specializedKey === "events/triage" ? (
      <ServicesPageEventsTriage locale={locale} metrics={metrics} feed={feed} />
    ) : specializedKey === "logs/audit-logs" ? (
      <ServicesPageLogsAudit locale={locale} metrics={metrics} feed={feed} />
    ) : specializedKey === "policies/effective-state" ? (
      <ServicesPagePoliciesEffectiveState locale={locale} metrics={metrics} feed={feed} />
    ) : specializedKey === "knowledge/capability-model" ? (
      <ServicesPageKnowledgeModel locale={locale} metrics={metrics} feed={feed} />
    ) : specializedKey === "knowledge/playbooks" ? (
      <ServicesPageKnowledgePlaybooks locale={locale} metrics={metrics} feed={feed} />
    ) : specializedKey === "settings/node-settings" ? (
      <ServicesPageSettingsNode locale={locale} metrics={metrics} feed={feed} />
    ) : specializedKey === "settings/runtime-parameters" ? (
      <ServicesPageSettingsRuntimeParameters locale={locale} metrics={metrics} feed={feed} />
    ) : specializedKey === "policies/publish-history" ? (
      <ServicesPagePoliciesPublishHistory locale={locale} metrics={metrics} feed={feed} />
    ) : null;

  const genericTemplate =
    activeCapability && activeSection && genericCopy ? (
      <ServicesPageTemplate
        topGridClassName="grid gap-4 xl:grid-cols-[minmax(0,1.15fr)_minmax(0,0.95fr)]"
        leadEyebrow={activeCapability.label}
        leadTitle={activeSection.title}
        leadDescription={activeSection.summary}
        asideEyebrow={genericCopy.asideEyebrow}
        asidePoints={activeSection.bullets}
        metrics={metrics}
        feedEyebrow={genericCopy.feedEyebrow}
        feedItems={feed}
        feedGridClassName="mt-4 grid gap-3 md:grid-cols-2 xl:grid-cols-4"
        feedHelperText={genericCopy.feedHelperText}
      />
    ) : null;

  return (
    <Content>
      <PageHeader>
        <div className="flex items-start justify-between gap-4 flex-wrap">
          <div className="max-w-4xl">
            <div className="text-[0.72rem] uppercase tracking-[0.16rem] text-text-muted">
              {contentTitle}
            </div>
            <h2 className="mt-2 text-3xl font-semibold text-text-primary">
              {activeSection?.title ?? capabilities[0]?.label ?? "Overview"}
            </h2>
            {activeSection ? (
              <p className="mt-3 max-w-3xl text-sm leading-7 text-text-muted">{activeSection.summary}</p>
            ) : null}
          </div>
          <div className="flex items-start gap-3 flex-wrap justify-end">
            {activeSection?.primaryHref && activeSection.primaryLabel ? (
              <Button asChild size="sm">
                <Link href={activeSection.primaryHref}>{activeSection.primaryLabel}</Link>
              </Button>
            ) : null}
            {activeSection?.secondaryHref && activeSection.secondaryLabel ? (
              <Button asChild variant="outline" size="sm">
                <Link href={activeSection.secondaryHref}>{activeSection.secondaryLabel}</Link>
              </Button>
            ) : null}
            {activeCapability ? (
              <div className="rounded-full border border-white/10 bg-white/5 px-4 py-2 text-sm text-text-muted">
                {activeCapability.label}
              </div>
            ) : null}
          </div>
        </div>
      </PageHeader>

      <PageBody>
        {activeSection ? (
          specializedContent ?? genericTemplate
        ) : (
          <div className="grid flex-1 grid-rows-[minmax(0,1fr)] gap-4 xl:grid-cols-[minmax(0,1fr)_360px]">
            <div className="h-full rounded-[1.25rem] border border-white/10 bg-white/5 px-5 py-5">
              <div className="text-[0.72rem] uppercase tracking-[0.16rem] text-text-muted">
                {currentCapability}
              </div>
              <h3 className="mt-3 text-2xl font-semibold text-text-primary">{capabilities[0]?.label}</h3>
              <p className="mt-3 text-sm leading-6 text-text-muted">{capabilities[0]?.description}</p>

              <div className="mt-6 grid gap-3 md:grid-cols-2 xl:grid-cols-3">
                {capabilities.map((capability) => (
                  <button
                    key={capability.id}
                    type="button"
                    onClick={() => onCapabilityOpen(capability.id, getCapabilityItems(capability)[0]?.id ?? "")}
                    className="rounded-2xl border border-white/10 bg-white/5 px-4 py-4 text-left transition-colors hover:border-white/20"
                  >
                    <div className="text-sm font-semibold text-text-primary">{capability.label}</div>
                    <div className="mt-2 text-sm leading-6 text-text-muted">{capability.description}</div>
                  </button>
                ))}
              </div>
            </div>

            <div className="h-full rounded-[1.25rem] border border-white/10 bg-white/5 px-5 py-5">
              <div className="text-[0.72rem] uppercase tracking-[0.16rem] text-text-muted">
                {drawerTitle}
              </div>
              <p className="mt-3 text-sm leading-6 text-text-primary">{emptyState}</p>
              <p className="mt-3 text-sm leading-6 text-text-muted">{drawerHint}</p>
            </div>
          </div>
        )}
      </PageBody>
    </Content>
  );
}
