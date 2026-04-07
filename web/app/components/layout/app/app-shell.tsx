"use client";

import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { useParams, usePathname, useRouter } from "next/navigation";
import { useLocale } from "../../locale-provider";
import { buildCapabilities, getServicesCopy, normalizeCapabilityId } from "../../services-workspace-config";
import { buildQuickFacts } from "../../services-workspace-derive";
import { getCapabilityItems } from "../../services-workspace/types";
import AppHeader from "./app-header";
import Sidebar from "./sidebar";
import SidebarDrawer from "./sidebar-drawer";
import { usePlatformSummary } from "../../platform-summary-provider";

export default function AppShell({ children }: { children: React.ReactNode }) {
  const params = useParams<{
    capability?: string;
    section?: string;
  }>();
  const { phase, summary } = usePlatformSummary();
  const { locale } = useLocale();
  const copy = getServicesCopy(locale);
  const pathname = usePathname();
  const router = useRouter();
  const capabilities = useMemo(() => buildCapabilities(locale), [locale]);
  const [openCapabilityId, setOpenCapabilityId] = useState<string | null>(null);
  const [drawerCapabilityId, setDrawerCapabilityId] = useState<string | null>(null);
  const closeTimerRef = useRef<ReturnType<typeof setTimeout> | null>(null);
  const openCapabilityIdRef = useRef<string | null>(null);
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
  const openCapability = drawerCapabilityId
    ? capabilities.find((capability) => capability.id === drawerCapabilityId) ?? null
    : null;

  const clearCloseTimer = useCallback(() => {
    if (closeTimerRef.current) {
      clearTimeout(closeTimerRef.current);
      closeTimerRef.current = null;
    }
  }, []);

  const closeDrawer = useCallback(() => {
    clearCloseTimer();
    setOpenCapabilityId(null);
    closeTimerRef.current = setTimeout(() => {
      setDrawerCapabilityId(null);
      closeTimerRef.current = null;
    }, 180);
  }, [clearCloseTimer]);

  useEffect(() => {
    return () => {
      if (closeTimerRef.current) {
        clearTimeout(closeTimerRef.current);
      }
    };
  }, []);

  useEffect(() => {
    openCapabilityIdRef.current = openCapabilityId;
  }, [openCapabilityId]);

  useEffect(() => {
    if (!openCapabilityId) {
      return;
    }

    function handleKeyDown(event: KeyboardEvent) {
      if (event.key === "Escape") {
        closeDrawer();
      }
    }

    window.addEventListener("keydown", handleKeyDown);
    return () => window.removeEventListener("keydown", handleKeyDown);
  }, [closeDrawer, openCapabilityId]);

  function hrefFor(nextCapability: string | null, nextSection: string | null) {
    if (!nextCapability) {
      return "/services";
    }
    if (!nextSection) {
      return `/services/${nextCapability}`;
    }
    return `/services/${nextCapability}/${nextSection}`;
  }

  function getCapabilityEntrySectionId(capabilityId: string) {
    const capability = capabilities.find((item) => item.id === capabilityId);
    if (!capability) {
      return null;
    }

    return capability.entrySectionId ?? getCapabilityItems(capability)[0]?.id ?? null;
  }

  useEffect(() => {
    if (openCapabilityIdRef.current) {
      closeDrawer();
    }
  }, [closeDrawer, pathname]);

  function toggleCapability(capabilityId: string) {
    const capability = capabilities.find((item) => item.id === capabilityId);
    const entrySectionId = getCapabilityEntrySectionId(capabilityId);

    if (!capability || !entrySectionId) {
      return;
    }

    if (capability.drawerEnabled === false) {
      clearCloseTimer();
      setOpenCapabilityId(null);
      setDrawerCapabilityId(null);
      router.replace(hrefFor(capabilityId, entrySectionId), { scroll: false });
      return;
    }

    if (openCapabilityId === capabilityId) {
      closeDrawer();
      return;
    }

    clearCloseTimer();
    setDrawerCapabilityId(capabilityId);
    setOpenCapabilityId(capabilityId);
  }

  const quickFacts = useMemo(
    () =>
      buildQuickFacts({
        activeCapability,
        activeSectionTitle: activeSection?.title,
        currentCapabilityLabel: copy.currentCapability,
        currentSectionLabel: copy.currentSection,
        locale,
        phase,
        summary
      }),
    [activeCapability, activeSection?.title, copy.currentCapability, copy.currentSection, locale, phase, summary]
  );

  return (
    <section className="app-shell space-y-0">
      <AppHeader eyebrow={copy.badge} title={copy.title} />

      <div className="app-shell__body">
        <Sidebar
          activeCapabilityId={activeCapability?.id ?? null}
          openCapabilityId={openCapability?.id ?? null}
          capabilities={capabilities}
          homeActive={pathname === "/services"}
          homeHref="/services"
          homeLabel={locale === "zh" ? "首页" : "Home"}
          railTitle={copy.railTitle}
          onToggle={toggleCapability}
        />
        <SidebarDrawer
          capabilities={capabilities}
          capability={openCapability}
          open={Boolean(openCapabilityId)}
          activeSectionId={activeSection?.id ?? null}
          hrefFor={hrefFor}
          onClose={closeDrawer}
          onSectionSelect={closeDrawer}
        />
        <div className="app-shell__content-area">
          <div className="app-shell__intro">
            <div>
              <h1 className="text-4xl font-semibold text-text-primary">{copy.title}</h1>
              <p className="mt-3 max-w-3xl text-base leading-7 text-text-muted">{copy.subtitle}</p>
            </div>
            <div className="grid gap-3 sm:grid-cols-3">
              {quickFacts.map((fact) => (
                <div key={fact.label} className="rounded-[1.25rem] border border-white/10 bg-white/5 px-4 py-4">
                  <div className="text-[0.72rem] uppercase tracking-[0.16rem] text-text-muted">{fact.label}</div>
                  <div className="mt-2 text-lg font-semibold text-text-primary">{fact.value}</div>
                </div>
              ))}
            </div>
          </div>

          {children}
        </div>
      </div>
    </section>
  );
}
