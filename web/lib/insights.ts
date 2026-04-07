import { apiFetch } from "./api";
import type {
  CollectionResponse,
  InsightDetail,
  InsightPreview,
  InsightsListQuery
} from "./contracts";
import { buildApiQueryString, emptyCollection } from "./query-state";

export async function loadInsights(): Promise<InsightPreview[]> {
  const response = await loadInsightCollection({
    page: 1,
    per_page: 100,
    sort_by: "date",
    sort_dir: "desc"
  });
  return response.items;
}

export async function loadInsightCollection(
  query: InsightsListQuery
): Promise<CollectionResponse<InsightPreview, InsightsListQuery>> {
  try {
    return await apiFetch<CollectionResponse<InsightPreview, InsightsListQuery>>(
      `/api/insights${buildApiQueryString(query)}`,
      {
        next: { revalidate: 15 }
      }
    );
  } catch {
    return emptyCollection(query);
  }
}

export async function loadInsight(id: string): Promise<InsightDetail | null> {
  try {
    return await apiFetch<InsightDetail | null>(`/api/insights/${id}`, {
      next: { revalidate: 15 }
    });
  } catch {
    return null;
  }
}
