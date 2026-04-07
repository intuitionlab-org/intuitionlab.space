import type { ComponentType, SVGProps } from "react";

export type ServicesPageType = "overview" | "operations" | "knowledge" | "settings";
export type ServicesWorkSurfaceType =
  | "entry"
  | "list"
  | "queue"
  | "history"
  | "workflow"
  | "detail"
  | "reference"
  | "form";

export type SectionItem = {
  id: string;
  title: string;
  summary: string;
  bullets: string[];
  pageType: ServicesPageType;
  workSurfaceType: ServicesWorkSurfaceType;
  primaryHref?: string;
  primaryLabel?: string;
  secondaryHref?: string;
  secondaryLabel?: string;
};

export type SectionCluster = {
  title: string;
  items: SectionItem[];
};

export type SectionGroup = {
  title: string;
  clusters?: SectionCluster[];
};

export type CapabilityDefinition = {
  id: string;
  label: string;
  subtitle: string;
  description: string;
  icon: ComponentType<SVGProps<SVGSVGElement>>;
  groups: SectionGroup[];
  entrySectionId?: string;
  drawerEnabled?: boolean;
};

export type ServicesCopy = {
  badge: string;
  title: string;
  subtitle: string;
  drawerTitle: string;
  drawerHint: string;
  railTitle: string;
  contentTitle: string;
  quickActions: string;
  emptyState: string;
  currentCapability: string;
  currentSection: string;
};

export function getSectionGroupItems(group: SectionGroup): SectionItem[] {
  return group.clusters?.flatMap((cluster) => cluster.items) ?? [];
}

export function getCapabilityItems(capability: Pick<CapabilityDefinition, "groups">): SectionItem[] {
  return capability.groups.flatMap((group) => getSectionGroupItems(group));
}
