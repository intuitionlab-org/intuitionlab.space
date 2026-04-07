import "server-only";

import { readFile } from "node:fs/promises";
import path from "node:path";
import type { ConceptGraph, ConceptGraphEdge, ConceptGraphNode } from "./contracts";

const DEFAULT_SURREAL_URL = "http://127.0.0.1:8000";
const DEFAULT_SURREAL_NS = "intuitionlab";
const DEFAULT_SURREAL_DB = "concepts";
const DEFAULT_SURREAL_USER = "root";
const DEFAULT_SURREAL_PASS = "root";

function surrealEndpoint() {
  return process.env.SURREAL_URL ?? DEFAULT_SURREAL_URL;
}

function surrealNamespace() {
  return process.env.SURREAL_NS ?? DEFAULT_SURREAL_NS;
}

function surrealDatabase() {
  return process.env.SURREAL_DB ?? DEFAULT_SURREAL_DB;
}

function surrealUsername() {
  return process.env.SURREAL_USER ?? DEFAULT_SURREAL_USER;
}

function surrealPassword() {
  return process.env.SURREAL_PASS ?? DEFAULT_SURREAL_PASS;
}

async function surrealSql(query: string) {
  return surrealSqlWithScope(query, surrealNamespace(), surrealDatabase());
}

async function surrealSqlWithScope(query: string, namespace: string, database: string) {
  const scopedQuery = `USE NS ${namespace} DB ${database};\n${query}`;

  const response = await fetch(`${surrealEndpoint()}/sql`, {
    method: "POST",
    headers: {
      Accept: "application/json",
      NS: namespace,
      DB: database,
      Authorization: `Basic ${Buffer.from(
        `${surrealUsername()}:${surrealPassword()}`
      ).toString("base64")}`
    },
    body: scopedQuery,
    cache: "no-store"
  });

  if (!response.ok) {
    throw new Error(`SurrealDB request failed: ${response.status} ${response.statusText}`);
  }

  return (await response.json()) as Array<{
    status: string;
    result?: unknown;
    detail?: string;
  }>;
}

function actualResults<T>(payload: Array<{ result?: unknown }>) {
  return payload.slice(1).map((item) => item.result as T);
}

async function ensureConceptSeed() {
  await surrealSqlWithScope(
    `DEFINE NAMESPACE IF NOT EXISTS ${surrealNamespace()}; DEFINE DATABASE IF NOT EXISTS ${surrealDatabase()};`,
    "main",
    "main"
  );

  const countPayload = await surrealSql("SELECT count() AS total FROM concept_node GROUP ALL;");
  const [countResult] = actualResults<Array<{ total?: number }>>(countPayload);
  const currentCount =
    ((countResult?.[0]?.total as number | undefined) ?? 0);

  if (currentCount > 0) {
    return;
  }

  const seedPath = path.join(process.cwd(), "..", "architecture", "concepts", "graph.surql");
  const seed = await readFile(seedPath, "utf8");
  const result = await surrealSql(seed);
  const failed = result.find((item) => item.status !== "OK");
  if (failed) {
    throw new Error(failed.detail ?? "SurrealQL seed failed");
  }
}

function asStringArray(value: unknown): string[] {
  return Array.isArray(value) ? value.filter((item): item is string => typeof item === "string") : [];
}

function hasView(raw: Record<string, unknown>, view: string): boolean {
  const views = raw.views;
  return Array.isArray(views) && views.some((item) => item === view);
}

function normalizeGraphKey(value: unknown): string {
  const raw = String(value ?? "");
  const separator = raw.indexOf(":");
  return separator >= 0 ? raw.slice(separator + 1) : raw;
}

function deriveLayerRef(raw: Record<string, unknown>, id: string, kind: string): string | null {
  if (typeof raw.layer_ref === "string") {
    return raw.layer_ref;
  }

  if (kind === "layer") {
    return id;
  }

  const prefixes = [
    "physical",
    "link",
    "network",
    "transport",
    "application",
    "business",
    "interaction",
    "scenario",
    "norm",
    "governance"
  ];

  for (const prefix of prefixes) {
    if (id === prefix || id.startsWith(`${prefix}_`)) {
      return prefix;
    }
  }

  if (kind === "point_subtype") {
    return "application";
  }

  return null;
}

function deriveCatalogGroup(raw: Record<string, unknown>, kind: string): string {
  if (typeof raw.catalog_group === "string") {
    return raw.catalog_group;
  }

  switch (kind) {
    case "entry":
      return "研究入口";
    case "grammar":
      return "结构语法";
    case "layer":
      return "主链层";
    case "grammar_term":
      return "语法术语";
    case "grammar_rule":
      return "语法规则";
    case "distinction_term":
      return "区分规则";
    case "point_subtype":
      return "点子类型";
    case "attribute_name":
      return "属性模式";
    case "attribute_value":
      return "属性值样本";
    case "global_boundary":
      return "全局边界";
    case "face_instance":
      return "面实例";
    case "point_instance":
      return "点实例";
    case "relation_type":
      return "关系类型";
    case "stix_reuse":
      return "STIX 复用";
    case "stix_sample":
      return "STIX 样本";
    default:
      return "其他";
  }
}

function mapNode(raw: Record<string, unknown>): ConceptGraphNode {
  const id = normalizeGraphKey(raw.id);
  const kind = String(raw.kind);

  return {
    id,
    kind,
    title: String(raw.title),
    summary: String(raw.summary),
    views: asStringArray(raw.views),
    catalog_group: deriveCatalogGroup(raw, kind),
    layer_ref: deriveLayerRef(raw, id, kind),
    point_name: typeof raw.point_name === "string" ? raw.point_name : null,
    native_faces: asStringArray(raw.native_faces),
    derived_faces: asStringArray(raw.derived_faces),
    boundaries: asStringArray(raw.boundaries),
    examples: asStringArray(raw.examples),
    details: asStringArray(raw.details),
    status: typeof raw.status === "string" ? raw.status : null,
    sort: Number(raw.sort ?? 0)
  };
}

function mapEdge(raw: Record<string, unknown>): ConceptGraphEdge {
  return {
    id: normalizeGraphKey(raw.id),
    kind: String(raw.kind),
    label: String(raw.label),
    from: normalizeGraphKey(raw.from ?? raw.out),
    to: normalizeGraphKey(raw.to ?? raw.in),
    sort: Number(raw.sort ?? 0)
  };
}

export async function fetchConceptGraph(): Promise<ConceptGraph> {
  await ensureConceptSeed();

  const payload = await surrealSql(
    "SELECT * FROM concept_node ORDER BY sort ASC; SELECT * FROM concept_edge ORDER BY sort ASC;"
  );

  const [rawNodes, rawEdges] = actualResults<Array<Record<string, unknown>>>(payload);
  const overviewNodeRecords = (rawNodes ?? []).filter((raw) => {
    if (hasView(raw, "overview")) {
      return true;
    }

    const kind = typeof raw.kind === "string" ? raw.kind : "";
    return !raw.views && (kind === "entry" || kind === "grammar" || kind === "layer");
  });

  const overviewIds = new Set(overviewNodeRecords.map((raw) => normalizeGraphKey(raw.id)));
  const overviewEdgeRecords = (rawEdges ?? []).filter((raw) => {
    const from = normalizeGraphKey(raw.from ?? raw.out);
    const to = normalizeGraphKey(raw.to ?? raw.in);
    return overviewIds.has(from) && overviewIds.has(to);
  });

  const catalogNodeRecords = (rawNodes ?? []).filter((raw) => {
    if (hasView(raw, "catalog") || hasView(raw, "overview")) {
      return true;
    }

    return !raw.views;
  });

  const catalogIds = new Set(catalogNodeRecords.map((raw) => normalizeGraphKey(raw.id)));
  const catalogEdgeRecords = (rawEdges ?? []).filter((raw) => {
    const from = normalizeGraphKey(raw.from ?? raw.out);
    const to = normalizeGraphKey(raw.to ?? raw.in);
    return catalogIds.has(from) && catalogIds.has(to);
  });

  const nodes = overviewNodeRecords.map(mapNode);
  const edges = overviewEdgeRecords.map(mapEdge);
  const catalog_nodes = catalogNodeRecords.map(mapNode);
  const catalog_edges = catalogEdgeRecords.map(mapEdge);

  return {
    title: "互联网暴露治理概念图",
    nodes,
    edges,
    catalog_nodes,
    catalog_edges
  };
}
