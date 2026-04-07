"use client";

import Link from "next/link";
import { useEffect, useMemo, useState } from "react";
import { Search, X } from "lucide-react";
import { cn } from "@lib/utils";
import { useIsMobile } from "../../../hooks/use-mobile";
import { useLocale } from "../../locale-provider";
import { ScrollArea } from "../../ui/scroll-area";
import { Sheet, SheetContent, SheetDescription, SheetHeader, SheetTitle } from "../../ui/sheet";
import type { CapabilityDefinition } from "../../services-workspace-config";
import { getCapabilityItems, getSectionGroupItems } from "../../services-workspace/types";

type SidebarDrawerProps = {
  capabilities: CapabilityDefinition[];
  capability: CapabilityDefinition | null;
  open: boolean;
  activeSectionId: string | null;
  hrefFor: (capability: string | null, section: string | null) => string;
  onClose: () => void;
  onSectionSelect: () => void;
};

type RecentSectionItem = {
  capabilityId: string;
  sectionId: string;
};

const RECENT_SECTIONS_STORAGE_KEY = "intuitionlab.services.recent-sections";

export default function SidebarDrawer({
  capabilities,
  capability,
  open,
  activeSectionId,
  hrefFor,
  onClose,
  onSectionSelect
}: SidebarDrawerProps) {
  const isMobile = useIsMobile();
  const { locale } = useLocale();
  const [query, setQuery] = useState("");
  const [recentItems, setRecentItems] = useState<RecentSectionItem[]>([]);
  const groups = capability?.groups ?? [];
  const normalizedQuery = query.trim().toLowerCase();
  const searchPlaceholder = locale === "zh" ? "检索页面" : "Search pages";
  const emptyMessage = locale === "zh" ? "没有找到匹配页面。" : "No matching pages.";
  const recentLabel = locale === "zh" ? "最近访问" : "Recent visits";

  const activeItem =
    groups.flatMap((group) => getSectionGroupItems(group)).find((item) => item.id === activeSectionId) ?? null;
  const activeHref = capability && activeItem ? hrefFor(capability.id, activeItem.id) : null;
  const activeRecentKey = capability && activeItem ? `${capability.id}/${activeItem.id}` : null;

  const filteredGroups = groups
    .map((group) => {
      const groupMatch = normalizedQuery ? group.title.toLowerCase().includes(normalizedQuery) : false;

      return {
        ...group,
        clusters: (group.clusters ?? [])
          .map((cluster) => {
            const clusterMatch = normalizedQuery
              ? cluster.title.toLowerCase().includes(normalizedQuery)
              : false;

            return {
              ...cluster,
              items: cluster.items.filter((item) => {
                if (!normalizedQuery || groupMatch || clusterMatch) {
                  return true;
                }
                const haystack = `${item.title} ${item.summary}`.toLowerCase();
                return haystack.includes(normalizedQuery);
              })
            };
          })
          .filter((cluster) => cluster.items.length > 0)
      };
    })
    .filter((group) => group.clusters.length > 0);

  function normalizeRecentEntries(parsed: unknown): RecentSectionItem[] {
    if (!Array.isArray(parsed)) {
      return [];
    }

    const normalized: RecentSectionItem[] = [];

    for (const entry of parsed) {
      if (!entry || typeof entry !== "object") {
        continue;
      }

      const capabilityId = typeof entry.capabilityId === "string" ? entry.capabilityId : null;
      const sectionId =
        typeof entry.sectionId === "string"
          ? entry.sectionId
          : typeof entry.href === "string"
            ? entry.href.split("/").filter(Boolean).at(-1) ?? null
            : null;

      if (!capabilityId || !sectionId) {
        continue;
      }

      const key = `${capabilityId}/${sectionId}`;
      if (normalized.some((item) => `${item.capabilityId}/${item.sectionId}` === key)) {
        continue;
      }

      normalized.push({ capabilityId, sectionId });
    }

    return normalized.slice(0, 8);
  }

  useEffect(() => {
    try {
      const raw = window.localStorage.getItem(RECENT_SECTIONS_STORAGE_KEY);
      if (!raw) {
        return;
      }

      setRecentItems(normalizeRecentEntries(JSON.parse(raw)));
    } catch {
      // Ignore malformed local cache and continue with an empty recent list.
    }
  }, []);

  useEffect(() => {
    if (!capability || !activeItem || !activeHref) {
      return;
    }

    setRecentItems((current) => {
      const nextEntry: RecentSectionItem = {
        capabilityId: capability.id,
        sectionId: activeItem.id
      };
      const next = [
        nextEntry,
        ...current.filter(
          (item) => !(item.capabilityId === nextEntry.capabilityId && item.sectionId === nextEntry.sectionId)
        )
      ].slice(0, 8);

      try {
        window.localStorage.setItem(RECENT_SECTIONS_STORAGE_KEY, JSON.stringify(next));
      } catch {
        // Ignore local persistence failures.
      }

      return next;
    });
  }, [activeHref, activeItem, capability]);

  const resolvedRecents = useMemo(() => {
    return recentItems
      .map((item) => {
        const recentCapability = capabilities.find((entry) => entry.id === item.capabilityId);
        const recentSection = recentCapability
          ? getCapabilityItems(recentCapability).find((entry) => entry.id === item.sectionId) ?? null
          : null;

        if (!recentCapability || !recentSection) {
          return null;
        }

        return {
          capabilityId: item.capabilityId,
          sectionId: item.sectionId,
          capabilityLabel: recentCapability.label,
          title: recentSection.title,
          href: hrefFor(item.capabilityId, item.sectionId)
        };
      })
      .filter((item): item is NonNullable<typeof item> => item !== null);
  }, [capabilities, hrefFor, recentItems]);

  const displayedRecents = useMemo(() => {
    if (!capability) {
      return [];
    }

    return resolvedRecents.filter((item) => item.capabilityId === capability.id).slice(0, 6);
  }, [capability, resolvedRecents]);

  if (!capability) {
    return null;
  }

  const drawerBody = (
    <div className="sidebar-drawer__surface" data-locale={locale}>
      <div className="sidebar-drawer__header">
        <label className="sidebar-drawer__search-field">
          <Search className="sidebar-drawer__search-icon h-4 w-4" aria-hidden="true" />
          <input
            type="search"
            value={query}
            onChange={(event) => setQuery(event.target.value)}
            placeholder={searchPlaceholder}
            className="sidebar-drawer__search-input"
          />
        </label>
        <button
          type="button"
          className="sidebar-drawer__close"
          onClick={onClose}
        >
          <X className="h-4 w-4" />
          <span className="sr-only">Close section drawer</span>
        </button>
      </div>
      <ScrollArea className="sidebar-drawer__scroll">
        <div className="sidebar-drawer__groups">
          {displayedRecents.length > 0 ? (
            <section className="sidebar-drawer__group sidebar-drawer__group--recent">
              <div className="sidebar-drawer__group-title-row">
                <div className="sidebar-drawer__group-title">{recentLabel}</div>
                <div className="sidebar-drawer__group-divider" />
              </div>
              <div className="sidebar-drawer__recent-grid">
                {displayedRecents.map((item) => (
                  <Link
                    key={`${item.capabilityId}/${item.sectionId}`}
                    href={item.href}
                    onClick={onSectionSelect}
                    className={cn(
                      "sidebar-drawer__item",
                      "sidebar-drawer__item--text",
                      `${item.capabilityId}/${item.sectionId}` === activeRecentKey
                        ? "sidebar-drawer__item--active"
                        : "sidebar-drawer__item--idle"
                    )}
                  >
                    <div className="sidebar-drawer__item-title">
                      {item.capabilityId === capability.id ? item.title : `${item.capabilityLabel} / ${item.title}`}
                    </div>
                  </Link>
                ))}
              </div>
            </section>
          ) : null}
          {filteredGroups.length > 0 ? (
            filteredGroups.map((group) => (
              <section key={group.title} className="sidebar-drawer__group">
                <div className="sidebar-drawer__group-meta">
                  <div className="sidebar-drawer__group-title-row">
                    <div className="sidebar-drawer__group-title">{group.title}</div>
                    <div className="sidebar-drawer__group-divider" />
                  </div>
                </div>
                <div className="sidebar-drawer__clusters">
                  {group.clusters.map((cluster) => (
                    <div key={`${group.title}-${cluster.title}`} className="sidebar-drawer__cluster">
                      {cluster.title ? (
                        <div className="sidebar-drawer__cluster-title">{cluster.title}</div>
                      ) : null}
                      <div className="sidebar-drawer__cluster-items">
                        {cluster.items.map((item) => {
                          const active = item.id === activeSectionId;

                          return (
                            <Link
                              key={item.id}
                              href={hrefFor(capability.id, item.id)}
                              onClick={onSectionSelect}
                              className={cn(
                                "sidebar-drawer__item",
                                "sidebar-drawer__item--text",
                                active ? "sidebar-drawer__item--active" : "sidebar-drawer__item--idle"
                              )}
                            >
                              <div className="sidebar-drawer__item-title">{item.title}</div>
                            </Link>
                          );
                        })}
                      </div>
                    </div>
                  ))}
                </div>
              </section>
            ))
          ) : (
            <div className="sidebar-drawer__empty">{emptyMessage}</div>
          )}
        </div>
      </ScrollArea>
    </div>
  );

  if (!isMobile) {
    return (
      <div className="sidebar-drawer__layer" data-open={open}>
        <button
          type="button"
          aria-label="Close section drawer"
          className="sidebar-drawer__backdrop"
          onClick={onClose}
        />
        <div className="sidebar-drawer__shell" data-open={open}>
          <aside className="sidebar-drawer" aria-label={capability.label} data-open={open}>
            {drawerBody}
          </aside>
        </div>
      </div>
    );
  }

  return (
    <Sheet open={open} onOpenChange={(nextOpen) => !nextOpen && onClose()}>
      <SheetContent
        side="left"
        className="sidebar-drawer__sheet w-[min(26rem,calc(100vw-1rem))] rounded-r-[1.5rem] p-0"
      >
        <SheetHeader className="sr-only">
          <SheetTitle>{capability.label}</SheetTitle>
          <SheetDescription>{capability.description}</SheetDescription>
        </SheetHeader>
        {drawerBody}
      </SheetContent>
    </Sheet>
  );
}
