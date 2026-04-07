"use client";

import { useDeferredValue, useMemo, useState } from "react";
import type { ConceptGraphEdge, ConceptGraphNode } from "@lib/contracts";
import { cn } from "@lib/utils";
import ConceptInstanceChainMap from "./concept-instance-chain-map";

type CatalogProps = {
  nodes: ConceptGraphNode[];
  edges: ConceptGraphEdge[];
  activeId: string;
  onSelect: (id: string) => void;
};

type GroupedNodes = {
  group: string;
  items: ConceptGraphNode[];
};

const KIND_LABELS: Record<string, string> = {
  entry: "研究入口",
  grammar: "结构语法",
  layer: "主链层",
  grammar_term: "语法术语",
  grammar_rule: "语法规则",
  distinction_term: "区分规则",
  point_subtype: "点子类型",
  attribute_name: "属性模式",
  attribute_value: "属性值样本",
  global_boundary: "全局边界",
  face_instance: "面实例",
  point_instance: "点实例",
  relation_type: "关系类型",
  stix_reuse: "STIX 复用",
  stix_sample: "STIX 样本"
};

const LAYER_LABELS: Record<string, string> = {
  physical: "物理层",
  link: "链路层",
  network: "网络层",
  transport: "传输层",
  application: "应用层",
  business: "业务层",
  interaction: "交互层",
  scenario: "场景层",
  norm: "规范层",
  governance: "治理层"
};

function statValue<T>(items: T[], predicate?: (item: T) => boolean) {
  return predicate ? items.filter(predicate).length : items.length;
}

function searchText(node: ConceptGraphNode) {
  return [
    node.title,
    node.summary,
    node.kind,
    node.catalog_group ?? "",
    node.layer_ref ?? "",
    node.point_name ?? "",
    ...node.boundaries,
    ...node.examples,
    ...node.details,
    ...node.native_faces,
    ...node.derived_faces
  ]
    .join(" ")
    .toLowerCase();
}

export default function ConceptCatalogBrowser({
  nodes,
  edges,
  activeId,
  onSelect
}: CatalogProps) {
  const [scopeFilter, setScopeFilter] = useState<"all" | "instance_chain">("all");
  const [kindFilter, setKindFilter] = useState<string>("all");
  const [layerFilter, setLayerFilter] = useState<string>("all");
  const [edgeKindFilter, setEdgeKindFilter] = useState<string>("all");
  const [query, setQuery] = useState("");
  const deferredQuery = useDeferredValue(query.trim().toLowerCase());

  const kinds = useMemo(() => {
    return [...new Set(nodes.map((node) => node.kind))].sort((left, right) => left.localeCompare(right));
  }, [nodes]);

  const layers = useMemo(() => {
    return [...new Set(nodes.flatMap((node) => (node.layer_ref ? [node.layer_ref] : [])))].sort(
      (left, right) => left.localeCompare(right)
    );
  }, [nodes]);

  const filteredNodes = useMemo(() => {
    return nodes.filter((node) => {
      if (scopeFilter === "instance_chain") {
        if (layerFilter === "all") {
          return false;
        }

        const instanceKinds = new Set([
          "layer",
          "face_instance",
          "point_instance",
          "attribute_value",
          "stix_sample"
        ]);

        const belongsToLayer =
          node.layer_ref === layerFilter || (node.kind === "layer" && node.id === layerFilter);

        if (!belongsToLayer || !instanceKinds.has(node.kind)) {
          return false;
        }
      }

      if (kindFilter !== "all" && node.kind !== kindFilter) {
        return false;
      }

      if (layerFilter !== "all" && node.layer_ref !== layerFilter) {
        return false;
      }

      if (deferredQuery.length > 0 && !searchText(node).includes(deferredQuery)) {
        return false;
      }

      return true;
    });
  }, [deferredQuery, kindFilter, layerFilter, nodes, scopeFilter]);

  const visibleNodeIds = useMemo(() => new Set(filteredNodes.map((node) => node.id)), [filteredNodes]);

  const candidateEdges = useMemo(() => {
    return edges.filter((edge) => visibleNodeIds.has(edge.from) && visibleNodeIds.has(edge.to));
  }, [edges, visibleNodeIds]);

  const edgeKinds = useMemo(() => {
    return [...new Set(candidateEdges.map((edge) => edge.kind))].sort((left, right) =>
      left.localeCompare(right)
    );
  }, [candidateEdges]);

  const filteredEdges = useMemo(() => {
    if (edgeKindFilter === "all") {
      return candidateEdges;
    }

    return candidateEdges.filter((edge) => edge.kind === edgeKindFilter);
  }, [candidateEdges, edgeKindFilter]);

  const edgeFilteredNodeIds = useMemo(() => {
    if (edgeKindFilter === "all") {
      return visibleNodeIds;
    }

    return new Set(filteredEdges.flatMap((edge) => [edge.from, edge.to]));
  }, [edgeKindFilter, filteredEdges, visibleNodeIds]);

  const grouped = useMemo<GroupedNodes[]>(() => {
    const map = new Map<string, ConceptGraphNode[]>();

    for (const node of filteredNodes) {
      if (!edgeFilteredNodeIds.has(node.id)) {
        continue;
      }

      const group = node.catalog_group ?? "其他";
      const current = map.get(group) ?? [];
      current.push(node);
      map.set(group, current);
    }

    return [...map.entries()]
      .map(([group, items]) => ({
        group,
        items: [...items].sort((left, right) => left.sort - right.sort || left.title.localeCompare(right.title))
      }))
      .sort((left, right) => left.items[0]!.sort - right.items[0]!.sort);
  }, [edgeFilteredNodeIds, filteredNodes]);

  return (
    <section className="subtle-panel space-y-6">
      <div className="flex items-start justify-between gap-4 flex-wrap">
        <div>
          <div className="text-sm uppercase tracking-[0.16rem] text-text-muted">Catalog</div>
          <h2 className="mt-2 text-2xl font-semibold text-text-primary">概念目录浏览</h2>
          <p className="mt-3 max-w-3xl text-sm leading-6 text-text-muted">
            这里不再只展示主链概览，而是把当前已经落进 SurrealQL 的语法层、属性模式层、关系类型层、面实例层、点实例层、属性值样本与 STIX 样本一起展开，按类别和归属层浏览。
          </p>
        </div>
        <div className="grid gap-3 sm:grid-cols-3">
          <div className="rounded-2xl border border-white/10 bg-white/5 px-4 py-3">
            <div className="text-xs uppercase tracking-[0.14rem] text-text-muted">Catalog Nodes</div>
            <div className="mt-2 text-2xl font-semibold text-text-primary">{statValue(nodes)}</div>
          </div>
          <div className="rounded-2xl border border-white/10 bg-white/5 px-4 py-3">
            <div className="text-xs uppercase tracking-[0.14rem] text-text-muted">Catalog Edges</div>
            <div className="mt-2 text-2xl font-semibold text-text-primary">{statValue(filteredEdges)}</div>
          </div>
          <div className="rounded-2xl border border-white/10 bg-white/5 px-4 py-3">
            <div className="text-xs uppercase tracking-[0.14rem] text-text-muted">Visible Results</div>
            <div className="mt-2 text-2xl font-semibold text-text-primary">{statValue(grouped.flatMap((group) => group.items))}</div>
          </div>
        </div>
      </div>

      <div className="grid gap-4 xl:grid-cols-[minmax(0,1fr)_minmax(0,1fr)]">
        <label className="space-y-2">
          <span className="text-sm uppercase tracking-[0.14rem] text-text-muted">Search</span>
          <input
            value={query}
            onChange={(event) => setQuery(event.target.value)}
            placeholder="搜索标题、摘要、属性名、边界或示例"
            className="w-full rounded-2xl border border-white/10 bg-[rgba(255,255,255,0.04)] px-4 py-3 text-sm text-text-primary outline-none transition-colors placeholder:text-text-muted focus:border-accent/50"
          />
        </label>

        <div className="grid gap-4 sm:grid-cols-2">
          <div className="space-y-2">
            <div className="text-sm uppercase tracking-[0.14rem] text-text-muted">Mode</div>
            <div className="flex flex-wrap gap-2">
              <button
                type="button"
                onClick={() => setScopeFilter("all")}
                className={cn(
                  "rounded-full border px-3 py-1.5 text-sm transition-colors",
                  scopeFilter === "all"
                    ? "border-accent/50 bg-accent/10 text-accent"
                    : "border-white/10 bg-white/5 text-text-primary hover:border-white/20"
                )}
              >
                全量目录
              </button>
              <button
                type="button"
                onClick={() => setScopeFilter("instance_chain")}
                className={cn(
                  "rounded-full border px-3 py-1.5 text-sm transition-colors",
                  scopeFilter === "instance_chain"
                    ? "border-accent/50 bg-accent/10 text-accent"
                    : "border-white/10 bg-white/5 text-text-primary hover:border-white/20"
                )}
              >
                实例链
              </button>
            </div>
          </div>

          <div className="space-y-2">
            <div className="text-sm uppercase tracking-[0.14rem] text-text-muted">Kind</div>
            <div className="flex flex-wrap gap-2">
              <button
                type="button"
                onClick={() => setKindFilter("all")}
                className={cn(
                  "rounded-full border px-3 py-1.5 text-sm transition-colors",
                  kindFilter === "all"
                    ? "border-accent/50 bg-accent/10 text-accent"
                    : "border-white/10 bg-white/5 text-text-primary hover:border-white/20"
                )}
              >
                全部
              </button>
              {kinds.map((kind) => (
                <button
                  key={kind}
                  type="button"
                  onClick={() => setKindFilter(kind)}
                  className={cn(
                    "rounded-full border px-3 py-1.5 text-sm transition-colors",
                    kindFilter === kind
                      ? "border-accent/50 bg-accent/10 text-accent"
                      : "border-white/10 bg-white/5 text-text-primary hover:border-white/20"
                  )}
                >
                  {KIND_LABELS[kind] ?? kind}
                </button>
              ))}
            </div>
          </div>

          <div className="space-y-2 sm:col-span-2">
            <div className="text-sm uppercase tracking-[0.14rem] text-text-muted">Layer</div>
            <div className="flex flex-wrap gap-2">
              <button
                type="button"
                onClick={() => setLayerFilter("all")}
                className={cn(
                  "rounded-full border px-3 py-1.5 text-sm transition-colors",
                  layerFilter === "all"
                    ? "border-accent/50 bg-accent/10 text-accent"
                    : "border-white/10 bg-white/5 text-text-primary hover:border-white/20"
                )}
              >
                全部
              </button>
              {layers.map((layer) => (
                <button
                  key={layer}
                  type="button"
                  onClick={() => setLayerFilter(layer)}
                  className={cn(
                    "rounded-full border px-3 py-1.5 text-sm transition-colors",
                    layerFilter === layer
                      ? "border-accent/50 bg-accent/10 text-accent"
                      : "border-white/10 bg-white/5 text-text-primary hover:border-white/20"
                  )}
                >
                  {LAYER_LABELS[layer] ?? layer}
                </button>
              ))}
            </div>
          </div>
        </div>
      </div>

      {scopeFilter === "instance_chain" && layerFilter === "all" ? (
        <div className="rounded-2xl border border-amber-400/20 bg-amber-500/10 px-4 py-4 text-sm text-amber-100">
          当前处于“实例链”模式。请先选择某一层，再只看该层的面、点、属性值样本与 STIX 观测样本。
        </div>
      ) : null}

      {candidateEdges.length > 0 ? (
        <section className="space-y-3">
          <div className="flex items-center justify-between gap-4 flex-wrap">
            <div className="text-sm uppercase tracking-[0.16rem] text-text-muted">Edge Types</div>
            <div className="text-sm text-text-muted">{candidateEdges.length} visible edges</div>
          </div>
          <div className="flex flex-wrap gap-2">
            <button
              type="button"
              onClick={() => setEdgeKindFilter("all")}
              className={cn(
                "rounded-full border px-3 py-1.5 text-sm transition-colors",
                edgeKindFilter === "all"
                  ? "border-accent/50 bg-accent/10 text-accent"
                  : "border-white/10 bg-white/5 text-text-primary hover:border-white/20"
              )}
            >
              全部边类型
            </button>
            {edgeKinds.map((kind) => {
              const count = candidateEdges.filter((edge) => edge.kind === kind).length;
              return (
                <button
                  key={kind}
                  type="button"
                  onClick={() => setEdgeKindFilter(kind)}
                  className={cn(
                    "rounded-full border px-3 py-1.5 text-sm transition-colors",
                    edgeKindFilter === kind
                      ? "border-accent/50 bg-accent/10 text-accent"
                      : "border-white/10 bg-white/5 text-text-primary hover:border-white/20"
                  )}
                >
                  {kind} · {count}
                </button>
              );
            })}
          </div>
        </section>
      ) : null}

      {scopeFilter === "instance_chain" && layerFilter !== "all" ? (
        <section className="space-y-4">
          <div className="flex items-start justify-between gap-4 flex-wrap">
            <div>
              <div className="text-sm uppercase tracking-[0.16rem] text-text-muted">Instance Chain</div>
              <h3 className="mt-2 text-xl font-semibold text-text-primary">
                {LAYER_LABELS[layerFilter] ?? layerFilter} 实例链局部图
              </h3>
            </div>
            <div className="text-sm text-text-muted">只展示该层的面、点、值样本与观测样本关系</div>
          </div>
          <ConceptInstanceChainMap
            nodes={filteredNodes.filter((node) => edgeFilteredNodeIds.has(node.id))}
            edges={filteredEdges}
            selectedId={activeId}
            onSelect={onSelect}
          />
        </section>
      ) : null}

      <div className="space-y-6">
        {grouped.map(({ group, items }) => (
          <section key={group} className="space-y-3">
            <div className="flex items-center justify-between gap-4 flex-wrap">
              <div className="text-sm uppercase tracking-[0.16rem] text-text-muted">{group}</div>
              <div className="text-sm text-text-muted">{items.length} items</div>
            </div>
            <div className="grid gap-3 md:grid-cols-2 2xl:grid-cols-3">
              {items.map((node) => (
                <button
                  key={node.id}
                  type="button"
                  onClick={() => onSelect(node.id)}
                  className={cn(
                    "rounded-2xl border px-4 py-4 text-left transition-colors",
                    activeId === node.id
                      ? "border-accent/50 bg-accent/10"
                      : "border-white/10 bg-white/5 hover:border-white/20"
                  )}
                >
                  <div className="flex items-start justify-between gap-3">
                    <div className="text-xs uppercase tracking-[0.14rem] text-text-muted">
                      {KIND_LABELS[node.kind] ?? node.kind}
                    </div>
                    {node.layer_ref ? (
                      <span className="rounded-full border border-white/10 px-2 py-1 text-[0.68rem] uppercase tracking-[0.12rem] text-accent-2">
                        {LAYER_LABELS[node.layer_ref] ?? node.layer_ref}
                      </span>
                    ) : null}
                  </div>
                  <div className="mt-2 font-semibold text-text-primary">{node.title}</div>
                  <div className="mt-2 text-sm leading-6 text-text-muted">{node.summary}</div>
                </button>
              ))}
            </div>
          </section>
        ))}

        {grouped.length === 0 ? (
          <div className="rounded-2xl border border-white/10 bg-white/5 px-4 py-6 text-sm text-text-muted">
            当前筛选条件下没有匹配项。
          </div>
        ) : null}
      </div>
    </section>
  );
}
