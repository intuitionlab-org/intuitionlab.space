"use client";

import { useMemo } from "react";
import { useRouter } from "next/navigation";
import { useLocale } from "./locale-provider";
import { buildCapabilities, getServicesCopy } from "./services-workspace-config";
import ServicesWorkspacePanel from "./services-workspace-panel";

export default function ServicesIndexContent() {
  const { locale } = useLocale();
  const copy = getServicesCopy(locale);
  const router = useRouter();
  const capabilities = useMemo(() => buildCapabilities(locale), [locale]);

  return (
    <ServicesWorkspacePanel
      activeCapability={null}
      activeSection={null}
      capabilities={capabilities}
      contentTitle={copy.contentTitle}
      currentCapability={copy.currentCapability}
      drawerHint={copy.drawerHint}
      drawerTitle={copy.drawerTitle}
      emptyState={copy.emptyState}
      locale={locale}
      metrics={[]}
      feed={[]}
      quickActions={copy.quickActions}
      onCapabilityOpen={(capabilityId, sectionId) =>
        router.replace(`/services/${capabilityId}/${sectionId}`, { scroll: false })
      }
    />
  );
}
