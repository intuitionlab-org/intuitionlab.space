import type { CollectionQuery, CollectionResponse } from "./contracts";

export type PageSearchParams = Record<string, string | string[] | undefined>;
export type SearchPageProps = {
  searchParams?: Promise<PageSearchParams>;
};

function firstValue(value: string | string[] | undefined): string | undefined {
  if (Array.isArray(value)) {
    return value[0];
  }
  return value;
}

export async function resolveSearchParams(
  searchParams?: Promise<PageSearchParams>
): Promise<PageSearchParams> {
  return (await searchParams) ?? {};
}

export function toPageSearchParams(
  searchParams: { entries(): IterableIterator<[string, string]> }
): PageSearchParams {
  const next: PageSearchParams = {};
  for (const [key, value] of searchParams.entries()) {
    next[key] = value;
  }
  return next;
}

export function readSearchParam(searchParams: PageSearchParams, key: string): string | undefined {
  return firstValue(searchParams[key]);
}

export function readChoiceParam(
  searchParams: PageSearchParams,
  key: string,
  allowed: readonly string[],
  fallback: string
): string {
  const value = readSearchParam(searchParams, key);
  if (!value || !allowed.includes(value)) {
    return fallback;
  }
  return value;
}

export function readPositiveIntParam(
  searchParams: PageSearchParams,
  key: string,
  fallback: number,
  allowed?: readonly number[]
): number {
  const value = readSearchParam(searchParams, key);
  const parsed = value ? Number.parseInt(value, 10) : Number.NaN;
  if (!Number.isFinite(parsed) || parsed < 1) {
    return fallback;
  }
  if (allowed && !allowed.includes(parsed)) {
    return fallback;
  }
  return parsed;
}

export function buildSearchHref(
  pathname: string,
  current: PageSearchParams,
  updates: Record<string, string | number | undefined>
): string {
  const next = new URLSearchParams();

  for (const [key, rawValue] of Object.entries(current)) {
    const value = firstValue(rawValue);
    if (value) {
      next.set(key, value);
    }
  }

  for (const [key, rawValue] of Object.entries(updates)) {
    if (rawValue === undefined || rawValue === "") {
      next.delete(key);
      continue;
    }
    next.set(key, String(rawValue));
  }

  const query = next.toString();
  return query ? `${pathname}?${query}` : pathname;
}

export function buildApiQueryString(
  query: Record<string, string | number | undefined | null>
): string {
  const params = new URLSearchParams();

  for (const [key, value] of Object.entries(query)) {
    if (value === undefined || value === null || value === "") {
      continue;
    }
    params.set(key, String(value));
  }

  const encoded = params.toString();
  return encoded ? `?${encoded}` : "";
}

export function emptyCollection<T, Q extends CollectionQuery>(
  query: Q
): CollectionResponse<T, Q> {
  return {
    items: [],
    page: {
      page: query.page,
      per_page: query.per_page,
      total_items: 0,
      total_pages: 0
    },
    query,
    summary: {
      total: 0
    }
  };
}
