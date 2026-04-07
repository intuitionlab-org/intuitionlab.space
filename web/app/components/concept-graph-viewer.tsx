"use client";

import { useMemo, useState } from "react";
import type { ConceptGraph, ConceptGraphEdge, ConceptGraphNode } from "@lib/contracts";
import { cn } from "@lib/utils";
import ConceptCatalogBrowser from "./concept-catalog-browser";
import ConceptNeighborhoodMap from "./concept-neighborhood-map";

type ViewerProps = {
  graph: ConceptGraph;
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

function relationItems(
  edges: ConceptGraphEdge[],
  lookup: Map<string, ConceptGraphNode>,
  selectedId: string,
  direction: "outgoing" | "incoming"
) {
  const filtered = edges.filter((edge) =>
    direction === "outgoing" ? edge.from === selectedId : edge.to === selectedId
  );

  return filtered.map((edge) => {
    const otherId = direction === "outgoing" ? edge.to : edge.from;
    return {
      edge,
      other: lookup.get(otherId)
    };
  });
}

export default function ConceptGraphViewer({ graph }: ViewerProps) {
  const initialSelection =
    graph.nodes.find((node) => node.kind === "layer")?.id ?? graph.nodes[0]?.id ?? "";
  const [selectedId, setSelectedId] = useState(initialSelection);

  const catalogLookup = useMemo(
    () => new Map(graph.catalog_nodes.map((node) => [node.id, node])),
    [graph.catalog_nodes]
  );

  const overviewLookup = useMemo(
    () => new Map(graph.nodes.map((node) => [node.id, node])),
    [graph.nodes]
  );

  const selected = catalogLookup.get(selectedId) ?? graph.catalog_nodes[0];

  const outgoing = useMemo(
    () => relationItems(graph.catalog_edges, catalogLookup, selected.id, "outgoing"),
    [graph.catalog_edges, catalogLookup, selected.id]
  );

  const incoming = useMemo(
    () => relationItems(graph.catalog_edges, catalogLookup, selected.id, "incoming"),
    [graph.catalog_edges, catalogLookup, selected.id]
  );

  const layerNodes = useMemo(
    () => graph.nodes.filter((node) => node.kind === "layer").sort((left, right) => left.sort - right.sort),
    [graph.nodes]
  );

  const chainEdges = graph.edges
    .filter((edge) => edge.kind === "main_chain")
    .sort((left, right) => left.sort - right.sort);

  return (
    <section className="card space-y-8">
      <div className="space-y-3">
        <p className="pill">Concept Graph</p>
        <h1 className="display">{graph.title}</h1>
        <p className="text-lg muted max-w-3xl">
          这张图直接由 SurrealDB 中的概念图数据驱动。左侧是可缩放、可拖拽浏览的概念结构图，右侧保留选中节点的语义细节和关系说明。
        </p>
      </div>

      <div className="subtle-panel space-y-4">
        <div className="text-sm uppercase tracking-[0.16rem] text-text-muted">Primary Chain</div>
        <div className="flex flex-wrap gap-3">
          {chainEdges.map((edge) => {
            const from = overviewLookup.get(edge.from);
            const to = overviewLookup.get(edge.to);
            if (!from || !to) return null;
            return (
              <div
                key={edge.id}
                className="rounded-2xl border border-white/10 bg-white/5 px-4 py-3 text-sm text-text-primary"
              >
                <span className="font-semibold">{from.title}</span>
                <span className="mx-2 text-text-muted">→</span>
                <span className="font-semibold">{to.title}</span>
                <span className="mx-2 text-text-muted">·</span>
                <span className="text-accent">{edge.label}</span>
              </div>
            );
          })}
        </div>
      </div>

      <div className="grid gap-6 2xl:grid-cols-[minmax(0,1.55fr)_360px]">
        <div className="space-y-6">
          <section className="subtle-panel space-y-4">
            <div className="flex items-start justify-between gap-4 flex-wrap">
              <div>
                <div className="text-sm uppercase tracking-[0.16rem] text-text-muted">Main Chain</div>
                <h2 className="mt-2 text-2xl font-semibold text-text-primary">主链总览</h2>
              </div>
              <div className="text-sm text-text-muted">
                主链图区只保留正式主层。研究入口与结构语法保留在目录中，不再放进这块图区。
              </div>
            </div>
            <div className="grid gap-6 xl:grid-cols-[320px_minmax(0,1fr)]">
              <div className="concept-main-chain space-y-4">
                {layerNodes.map((node, index) => (
                  <div key={node.id} className="space-y-3">
                    <button
                      type="button"
                      onClick={() => setSelectedId(node.id)}
                      className={cn(
                        "w-full rounded-2xl border px-4 py-4 text-left transition-colors",
                        selected.id === node.id
                          ? "border-accent/50 bg-accent/10"
                          : "border-white/10 bg-white/5 hover:border-white/20"
                      )}
                    >
                      <div className="text-xs uppercase tracking-[0.14rem] text-text-muted">{node.point_name}</div>
                      <div className="mt-2 text-lg font-semibold text-text-primary">{node.title}</div>
                      <div className="mt-2 text-sm leading-6 text-text-muted">{node.summary}</div>
                    </button>

                    {index < layerNodes.length - 1 ? (
                      <div className="concept-main-chain__arrow" aria-hidden="true">
                        <span />
                      </div>
                    ) : null}
                  </div>
                ))}
              </div>

              <div className="space-y-4">
                <div className="flex items-start justify-between gap-4 flex-wrap">
                  <div>
                    <div className="text-sm uppercase tracking-[0.16rem] text-text-muted">Neighborhood</div>
                    <h3 className="mt-2 text-xl font-semibold text-text-primary">局部关系图</h3>
                  </div>
                  <div className="max-w-xl text-sm text-text-muted">
                    这里展示当前选中概念的一跳邻域结构。关系图使用主内容区宽度，并保留缩放与拖拽能力。
                  </div>
                </div>
                <ConceptNeighborhoodMap
                  nodes={graph.catalog_nodes}
                  edges={graph.catalog_edges}
                  selectedId={selected.id}
                  onSelect={setSelectedId}
                />
              </div>
            </div>
          </section>
        </div>

        <aside className="space-y-6">
          <section className="subtle-panel space-y-4">
            <div className="flex items-start justify-between gap-4 flex-wrap">
              <div>
                <div className="text-sm uppercase tracking-[0.16rem] text-text-muted">{selected.kind}</div>
                <h2 className="mt-2 text-3xl font-semibold">{selected.title}</h2>
              </div>
              <div className="flex flex-wrap gap-2">
                {selected.layer_ref ? (
                  <div className="pill">{LAYER_LABELS[selected.layer_ref] ?? selected.layer_ref}</div>
                ) : null}
                {selected.catalog_group ? <div className="pill">{selected.catalog_group}</div> : null}
                {selected.point_name ? <div className="pill">{selected.point_name}</div> : null}
              </div>
            </div>
            <p className="text-base text-text-primary">{selected.summary}</p>
            {selected.details.length > 0 ? (
              <ul className="grid gap-2 text-sm text-text-muted">
                {selected.details.map((item) => (
                  <li key={item} className="rounded-xl border border-white/8 bg-white/5 px-3 py-2">
                    {item}
                  </li>
                ))}
              </ul>
            ) : null}
          </section>

          <section className="subtle-panel space-y-3">
            <div className="text-sm uppercase tracking-[0.16rem] text-text-muted">Faces</div>
            <div className="space-y-3">
              <div>
                <div className="mb-2 text-sm font-semibold text-text-primary">Native Faces</div>
                <div className="flex flex-wrap gap-2">
                  {selected.native_faces.length > 0 ? (
                    selected.native_faces.map((face) => (
                      <span key={face} className="pill">
                        {face}
                      </span>
                    ))
                  ) : (
                    <span className="text-sm text-text-muted">None</span>
                  )}
                </div>
              </div>
              <div>
                <div className="mb-2 text-sm font-semibold text-text-primary">Derived Faces</div>
                <div className="flex flex-wrap gap-2">
                  {selected.derived_faces.length > 0 ? (
                    selected.derived_faces.map((face) => (
                      <span key={face} className="pill">
                        {face}
                      </span>
                    ))
                  ) : (
                    <span className="text-sm text-text-muted">None</span>
                  )}
                </div>
              </div>
            </div>
          </section>

          <section className="subtle-panel space-y-3">
            <div className="text-sm uppercase tracking-[0.16rem] text-text-muted">Boundaries</div>
            {selected.boundaries.length > 0 ? (
              <ul className="space-y-2 text-sm text-text-primary">
                {selected.boundaries.map((boundary) => (
                  <li key={boundary} className="rounded-xl border border-white/8 bg-white/5 px-3 py-2">
                    {boundary}
                  </li>
                ))}
              </ul>
            ) : (
              <div className="text-sm text-text-muted">No boundary notes for this node.</div>
            )}
          </section>

          <section className="subtle-panel space-y-3">
            <div className="text-sm uppercase tracking-[0.16rem] text-text-muted">Outgoing Relations</div>
            {outgoing.length > 0 ? (
              <div className="space-y-3">
                {outgoing.map(({ edge, other }) => (
                  <div key={edge.id} className="rounded-2xl border border-white/10 bg-white/5 px-4 py-3">
                    <div className="text-xs uppercase tracking-[0.14rem] text-accent">{edge.kind}</div>
                    <div className="mt-1 text-sm text-text-primary">
                      <span className="font-semibold">{selected.title}</span>
                      <span className="mx-2 text-text-muted">→</span>
                      <span className="font-semibold">{other?.title ?? edge.to}</span>
                    </div>
                    <div className="mt-2 text-sm text-text-muted">{edge.label}</div>
                  </div>
                ))}
              </div>
            ) : (
              <div className="text-sm text-text-muted">No outgoing relations.</div>
            )}
          </section>

          <section className="subtle-panel space-y-3">
            <div className="text-sm uppercase tracking-[0.16rem] text-text-muted">Incoming Relations</div>
            {incoming.length > 0 ? (
              <div className="space-y-3">
                {incoming.map(({ edge, other }) => (
                  <div key={edge.id} className="rounded-2xl border border-white/10 bg-white/5 px-4 py-3">
                    <div className="text-xs uppercase tracking-[0.14rem] text-accent">{edge.kind}</div>
                    <div className="mt-1 text-sm text-text-primary">
                      <span className="font-semibold">{other?.title ?? edge.from}</span>
                      <span className="mx-2 text-text-muted">→</span>
                      <span className="font-semibold">{selected.title}</span>
                    </div>
                    <div className="mt-2 text-sm text-text-muted">{edge.label}</div>
                  </div>
                ))}
              </div>
            ) : (
              <div className="text-sm text-text-muted">No incoming relations.</div>
            )}
          </section>

          <section className="subtle-panel space-y-3">
            <div className="text-sm uppercase tracking-[0.16rem] text-text-muted">Examples</div>
            <div className="flex flex-wrap gap-2">
              {selected.examples.length > 0 ? (
                selected.examples.map((example) => (
                  <span key={example} className="pill">
                    {example}
                  </span>
                ))
              ) : (
                <span className="text-sm text-text-muted">No examples.</span>
              )}
            </div>
          </section>
        </aside>
      </div>

      <ConceptCatalogBrowser
        nodes={graph.catalog_nodes}
        edges={graph.catalog_edges}
        activeId={selected.id}
        onSelect={setSelectedId}
      />
    </section>
  );
}
