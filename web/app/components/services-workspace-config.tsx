import {
  Activity,
  BookOpenText,
  LayoutDashboard,
  Logs,
  Settings2,
  Shield
} from "lucide-react";
import type { Locale } from "@lib/i18n";
import { getServicesCopy } from "./services-workspace/copy";
import { createEventsCapability } from "./services-workspace/events-capability";
import { createKnowledgeCapability } from "./services-workspace/knowledge-capability";
import { createLogsCapability } from "./services-workspace/logs-capability";
import { createOverviewCapability } from "./services-workspace/overview-capability";
import { createPoliciesCapability } from "./services-workspace/policies-capability";
import { createSettingsCapability } from "./services-workspace/settings-capability";
import type { CapabilityDefinition, ServicesCopy } from "./services-workspace/types";

const capabilityIcons = {
  overview: LayoutDashboard,
  policies: Shield,
  events: Activity,
  logs: Logs,
  knowledge: BookOpenText,
  settings: Settings2
} as const;

export const capabilityOrder = ["overview", "policies", "events", "logs", "knowledge", "settings"] as const;

export type CapabilityKey = (typeof capabilityOrder)[number];

export function normalizeCapabilityId(value: string | null | undefined) {
  if (!value) {
    return null;
  }
  return capabilityOrder.includes(value as CapabilityKey) ? value : null;
}

export function buildCapabilities(locale: Locale): CapabilityDefinition[] {
  return [
    { id: "overview", icon: capabilityIcons.overview, ...createOverviewCapability(locale) },
    { id: "policies", icon: capabilityIcons.policies, ...createPoliciesCapability(locale) },
    { id: "events", icon: capabilityIcons.events, ...createEventsCapability(locale) },
    { id: "logs", icon: capabilityIcons.logs, ...createLogsCapability(locale) },
    { id: "knowledge", icon: capabilityIcons.knowledge, ...createKnowledgeCapability(locale) },
    { id: "settings", icon: capabilityIcons.settings, ...createSettingsCapability(locale) }
  ];
}

export { getServicesCopy };
export type { CapabilityDefinition, ServicesCopy };
