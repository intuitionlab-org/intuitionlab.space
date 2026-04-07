"use client";

import Link from "next/link";
import { Home } from "lucide-react";
import type { CapabilityDefinition } from "../../services-workspace-config";

type SidebarProps = {
  activeCapabilityId: string | null;
  openCapabilityId: string | null;
  capabilities: CapabilityDefinition[];
  homeActive: boolean;
  homeHref: string;
  homeLabel: string;
  railTitle: string;
  onToggle: (capabilityId: string) => void;
};

export default function Sidebar({
  activeCapabilityId,
  openCapabilityId,
  capabilities,
  homeActive,
  homeHref,
  homeLabel,
  railTitle,
  onToggle
}: SidebarProps) {
  const emphasizedCapabilityId = openCapabilityId ?? activeCapabilityId;

  return (
    <nav className="sidebar" aria-label={railTitle}>
      <div className="sidebar__title">{railTitle}</div>
      <ul className="sidebar__list">
        <li>
          <Link
            href={homeHref}
            aria-current={homeActive ? "page" : undefined}
            data-active={homeActive}
            data-emphasized={homeActive}
            className="sidebar__item"
          >
            <span className="sidebar__icon" aria-hidden="true">
              <Home className="h-[1.45rem] w-[1.45rem]" />
            </span>
            <span className="sidebar__label">{homeLabel}</span>
          </Link>
        </li>
        {capabilities.map((capability) => {
          const active = capability.id === activeCapabilityId;
          const open = capability.id === openCapabilityId;
          const emphasized = capability.id === emphasizedCapabilityId;
          const hasDrawer = capability.drawerEnabled !== false;
          const Icon = capability.icon;

          return (
            <li key={capability.id}>
              <button
                type="button"
                aria-pressed={active}
                aria-expanded={hasDrawer ? open : undefined}
                data-active={active}
                data-open={open}
                data-emphasized={emphasized}
                data-drawer={hasDrawer}
                className="sidebar__item"
                onClick={() => onToggle(capability.id)}
              >
                <span className="sidebar__icon" aria-hidden="true">
                  <Icon className="h-[1.45rem] w-[1.45rem]" />
                </span>
                <span className="sidebar__label">{capability.label}</span>
              </button>
            </li>
          );
        })}
      </ul>
    </nav>
  );
}
