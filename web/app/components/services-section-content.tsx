"use client";

import { useMemo } from "react";
import { useParams, useRouter } from "next/navigation";
import { useLocale } from "./locale-provider";
import { buildCapabilities, getServicesCopy, normalizeCapabilityId } from "./services-workspace-config";
import { buildActiveFeed, buildActiveMetrics } from "./services-workspace-derive";
import { getCapabilityItems } from "./services-workspace/types";
import ServicesWorkspacePanel from "./services-workspace-panel";
import { usePlatformSummary } from "./platform-summary-provider";

export default function ServicesSectionContent() {
  const params = useParams<{
    capability?: string;
    section?: string;
  }>();
  const { phase, summary } = usePlatformSummary();
  const { locale } = useLocale();
  const copy = getServicesCopy(locale);
  const router = useRouter();
  const capabilities = useMemo(() => buildCapabilities(locale), [locale]);
  const activeCapabilityId = normalizeCapabilityId(
    typeof params?.capability === "string" ? params.capability : null
  );
  const activeSectionId =
    typeof params?.section === "string" ? params.section : null;
  const activeCapability = activeCapabilityId
    ? capabilities.find((capability) => capability.id === activeCapabilityId) ?? null
    : null;
  const activeSection = activeCapability
    ? getCapabilityItems(activeCapability).find((item) => item.id === activeSectionId) ??
      getCapabilityItems(activeCapability)[0]
    : null;

  const metrics = useMemo(
    () =>
      buildActiveMetrics({
        activeCapability,
        activeSectionTitle: activeSection?.title,
        locale,
        phase,
        summary
      }),
    [activeCapability, activeSection?.title, locale, phase, summary]
  );

  const feed = useMemo(
    () =>
      buildActiveFeed({
        activeCapability,
        locale,
        phase,
        summary
      }),
    [activeCapability, locale, phase, summary]
  );

  return (
    <ServicesWorkspacePanel
      activeCapability={activeCapability}
      activeSection={activeSection ?? null}
      capabilities={capabilities}
      contentTitle={copy.contentTitle}
      currentCapability={copy.currentCapability}
      drawerHint={copy.drawerHint}
      drawerTitle={copy.drawerTitle}
      emptyState={copy.emptyState}
      locale={locale}
      metrics={metrics}
      feed={feed}
      quickActions={copy.quickActions}
      onCapabilityOpen={(capabilityId, sectionId) =>
        router.replace(`/services/${capabilityId}/${sectionId}`, { scroll: false })
      }
    />
  );
}
