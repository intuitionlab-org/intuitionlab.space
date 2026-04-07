import { apiFetch } from "./api";
import type {
  CollectionResponse,
  DdpEvent,
  DdpEventListQuery,
  DdpIncident,
  DdpIncidentListQuery
} from "./contracts";
import { buildApiQueryString, emptyCollection } from "./query-state";

export async function loadDdpEventCollection(
  query: DdpEventListQuery
): Promise<CollectionResponse<DdpEvent, DdpEventListQuery>> {
  try {
    return await apiFetch<CollectionResponse<DdpEvent, DdpEventListQuery>>(
      `/api/ddp/events${buildApiQueryString(query)}`,
      {
        next: { revalidate: 15 }
      }
    );
  } catch {
    return emptyCollection(query);
  }
}

export async function loadDdpIncidentCollection(
  query: DdpIncidentListQuery
): Promise<CollectionResponse<DdpIncident, DdpIncidentListQuery>> {
  try {
    return await apiFetch<CollectionResponse<DdpIncident, DdpIncidentListQuery>>(
      `/api/ddp/incidents${buildApiQueryString(query)}`,
      {
        next: { revalidate: 15 }
      }
    );
  } catch {
    return emptyCollection(query);
  }
}
