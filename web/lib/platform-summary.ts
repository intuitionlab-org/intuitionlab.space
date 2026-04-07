import {
  type AcgConfig,
  type AcgUpstreamTarget,
  type DdpEvent,
  type DdpIncident,
  type DdpResource,
  type InsightPreview,
  type PlatformSummaryContract
} from "./contracts";
import { apiFetch } from "./api";

export type PlatformSummary = {
  apiStatus: string;
  partialFailure: boolean;
  insights: InsightPreview[];
  acgConfigs: AcgConfig[];
  acgUpstreams: AcgUpstreamTarget[];
  ddpResources: DdpResource[];
  ddpEvents: DdpEvent[];
  ddpIncidents: DdpIncident[];
};

export type PlatformSummaryPhase = "loading" | "degraded" | "live";

export function emptyPlatformSummary(): PlatformSummary {
  return {
    apiStatus: "offline",
    partialFailure: true,
    insights: [],
    acgConfigs: [],
    acgUpstreams: [],
    ddpResources: [],
    ddpEvents: [],
    ddpIncidents: []
  };
}

function mapPlatformSummary(payload: PlatformSummaryContract): PlatformSummary {
  return {
    apiStatus: payload.api_status,
    partialFailure: false,
    insights: payload.insights,
    acgConfigs: payload.acg_configs,
    acgUpstreams: payload.acg_upstreams,
    ddpResources: payload.ddp_resources,
    ddpEvents: payload.ddp_events,
    ddpIncidents: payload.ddp_incidents
  };
}

export async function fetchPlatformSummary(): Promise<PlatformSummary> {
  const payload = await apiFetch<PlatformSummaryContract>("/api/platform/summary", {
    next: { revalidate: 15 }
  });
  return mapPlatformSummary(payload);
}

export async function loadPlatformSummary(): Promise<PlatformSummary> {
  try {
    return await fetchPlatformSummary();
  } catch {
    return emptyPlatformSummary();
  }
}
