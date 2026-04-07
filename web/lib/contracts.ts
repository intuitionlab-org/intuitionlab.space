export type HealthStatus = {
  status: string;
};

export type ConceptGraphNode = {
  id: string;
  kind: string;
  title: string;
  summary: string;
  views: string[];
  catalog_group?: string | null;
  layer_ref?: string | null;
  point_name?: string | null;
  native_faces: string[];
  derived_faces: string[];
  boundaries: string[];
  examples: string[];
  details: string[];
  status?: string | null;
  sort: number;
};

export type ConceptGraphEdge = {
  id: string;
  kind: string;
  label: string;
  from: string;
  to: string;
  sort: number;
};

export type ConceptGraph = {
  title: string;
  nodes: ConceptGraphNode[];
  edges: ConceptGraphEdge[];
  catalog_nodes: ConceptGraphNode[];
  catalog_edges: ConceptGraphEdge[];
};

export type CollectionQuery = {
  page: number;
  per_page: number;
  sort_by?: string | null;
  sort_dir?: string | null;
};

export type CollectionPage = {
  page: number;
  per_page: number;
  total_items: number;
  total_pages: number;
};

export type CollectionSummary = {
  total: number;
};

export type CollectionResponse<T, Q> = {
  items: T[];
  page: CollectionPage;
  query: Q;
  summary?: CollectionSummary | null;
};

export type InsightPreview = {
  id: string;
  title: string;
  date: string;
};

export type InsightsListQuery = CollectionQuery;

export type AcgConfigListQuery = CollectionQuery & {
  environment?: string | null;
  status?: string | null;
};

export type AcgUpstreamListQuery = CollectionQuery & {
  zone?: string | null;
};

export type InsightDetail = {
  id: string;
  title: string;
  date: string;
  subtitle?: string | null;
  body: string;
};

export type PlatformSummaryContract = {
  api_status: string;
  insights: InsightPreview[];
  acg_configs: AcgConfig[];
  acg_upstreams: AcgUpstreamTarget[];
  ddp_resources: DdpResource[];
  ddp_events: DdpEvent[];
  ddp_incidents: DdpIncident[];
};

export type AcgConfig = {
  id: string;
  name: string;
  slug: string;
  host: string;
  upstream_id: string;
  upstream_name: string;
  upstream_base_url: string;
  certificate_ref?: string | null;
  environment: string;
  path_mode: string;
  status: string;
  created_at: string;
};

export type AcgUpstreamTarget = {
  id: string;
  name: string;
  slug: string;
  base_url: string;
  zone: string;
  created_at: string;
};

export type DdpResource = {
  id: string;
  name: string;
  protocol: string;
  entry_slug: string;
  response_profile: string;
  deployment_zone: string;
  status: string;
  tags: string[];
  created_at: string;
};

export type DdpEvent = {
  id: string;
  asset_entry_slug: string;
  title: string;
  source_ip: string;
  attack_phase: string;
  risk_level: string;
  status: string;
  summary: string;
  observed_at: string;
};

export type DdpEventListQuery = CollectionQuery & {
  asset_entry_slug?: string | null;
  attack_phase?: string | null;
  risk_level?: string | null;
  status?: string | null;
};

export type DdpIncident = {
  id: string;
  event_id: string;
  asset_entry_slug: string;
  title: string;
  status: string;
  verdict: string;
  summary: string;
  created_at: string;
};

export type DdpIncidentListQuery = CollectionQuery & {
  event_id?: string | null;
  status?: string | null;
  verdict?: string | null;
};
