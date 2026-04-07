import { apiFetch } from "./api";
import type {
  AcgConfig,
  AcgConfigListQuery,
  AcgUpstreamListQuery,
  AcgUpstreamTarget,
  CollectionResponse
} from "./contracts";
import { buildApiQueryString, emptyCollection } from "./query-state";

export async function loadAcgConfigCollection(
  query: AcgConfigListQuery
): Promise<CollectionResponse<AcgConfig, AcgConfigListQuery>> {
  try {
    return await apiFetch<CollectionResponse<AcgConfig, AcgConfigListQuery>>(
      `/api/acg/configs${buildApiQueryString(query)}`,
      {
        next: { revalidate: 15 }
      }
    );
  } catch {
    return emptyCollection(query);
  }
}

export async function loadAcgUpstreamCollection(
  query: AcgUpstreamListQuery
): Promise<CollectionResponse<AcgUpstreamTarget, AcgUpstreamListQuery>> {
  try {
    return await apiFetch<CollectionResponse<AcgUpstreamTarget, AcgUpstreamListQuery>>(
      `/api/acg/upstreams${buildApiQueryString(query)}`,
      {
        next: { revalidate: 15 }
      }
    );
  } catch {
    return emptyCollection(query);
  }
}
