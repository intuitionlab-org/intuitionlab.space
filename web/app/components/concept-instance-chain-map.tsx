"use client";

import { Background, MarkerType, Position, ReactFlow, type Edge, type Node } from "@xyflow/react";
import { useMemo } from "react";
import type { ConceptGraphEdge, ConceptGraphNode } from "@lib/contracts";

type InstanceChainProps = {
  nodes: ConceptGraphNode[];
  edges: ConceptGraphEdge[];
  selectedId: string;
  onSelect: (id: string) => void;
};

const X_BY_KIND: Record<string, number> = {
  layer: 40,
  face_instance: 300,
  point_instance: 560,
  attribute_value: 840,
  stix_sample: 1120
};

const TITLE_BY_KIND: Record<string, string> = {
  layer: "层",
  face_instance: "面实例",
  point_instance: "点实例",
  attribute_value: "属性值样本",
  stix_sample: "STIX 样本"
};

function edgeColor(kind: string) {
  switch (kind) {
    case "has_face":
    case "derives_face":
    case "contains_point":
      return "#88d66c";
    case "sample_value":
    case "example_value":
    case "records_value":
      return "#59e0da";
    case "observes":
    case "sights":
    case "supports_exposure":
    case "stix_sample":
      return "#f0c674";
    case "instance_carried":
    case "instance_entry_to_resource":
    case "instance_trigger":
    case "instance_orchestrated_into":
    case "instance_adoption":
    case "instance_constraint":
    case "instance_uphold":
      return "#e86e6f";
    default:
      return "#b6b4cc";
  }
}

function groupOrder(kind: string) {
  switch (kind) {
    case "layer":
      return 0;
    case "face_instance":
      return 1;
    case "point_instance":
      return 2;
    case "attribute_value":
      return 3;
    case "stix_sample":
      return 4;
    default:
      return 99;
  }
}

export default function ConceptInstanceChainMap({
  nodes,
  edges,
  selectedId,
  onSelect
}: InstanceChainProps) {
  const flow = useMemo(() => {
    const grouped = new Map<string, ConceptGraphNode[]>();

    for (const node of [...nodes].sort((left, right) => left.sort - right.sort)) {
      const key = node.kind;
      const current = grouped.get(key) ?? [];
      current.push(node);
      grouped.set(key, current);
    }

    const flowNodes: Node[] = [];

    for (const [kind, items] of [...grouped.entries()].sort(
      (left, right) => groupOrder(left[0]) - groupOrder(right[0])
    )) {
      const x = X_BY_KIND[kind] ?? 1380;

      items.forEach((node, index) => {
        flowNodes.push({
          id: node.id,
          position: { x, y: 36 + index * 108 },
          data: { label: node.title },
          sourcePosition: Position.Right,
          targetPosition: Position.Left,
          draggable: false,
          selectable: true,
          style: {
            width: kind === "layer" ? 210 : 220,
            borderRadius: 18,
            border:
              node.id === selectedId
                ? "1px solid rgba(232,110,111,0.52)"
                : "1px solid rgba(255,255,255,0.1)",
            background:
              node.id === selectedId ? "rgba(232,110,111,0.16)" : "rgba(255,255,255,0.05)",
            color: "#f7f2ff",
            padding: 14,
            fontSize: 13,
            fontWeight: 650
          }
        });
      });

      flowNodes.push({
        id: `header-${kind}`,
        position: { x, y: -28 },
        data: { label: TITLE_BY_KIND[kind] ?? kind },
        draggable: false,
        selectable: false,
        style: {
          width: 180,
          borderRadius: 999,
          border: "1px solid rgba(255,255,255,0.08)",
          background: "rgba(255,255,255,0.03)",
          color: "#a0a0b7",
          padding: 10,
          fontSize: 11,
          fontWeight: 700,
          textTransform: "uppercase",
          letterSpacing: "0.14rem"
        }
      });
    }

    const visibleIds = new Set(nodes.map((node) => node.id));
    const flowEdges: Edge[] = edges
      .filter((edge) => visibleIds.has(edge.from) && visibleIds.has(edge.to))
      .map((edge) => ({
        id: edge.id,
        source: edge.from,
        target: edge.to,
        type: "smoothstep",
        label: edge.label,
        markerEnd: { type: MarkerType.ArrowClosed, color: edgeColor(edge.kind) },
        style: { stroke: edgeColor(edge.kind), strokeWidth: 1.8 },
        labelStyle: { fill: "#d7d6e6", fontSize: 11, fontWeight: 600 },
        labelBgStyle: { fill: "rgba(5,5,16,0.92)" },
        labelBgPadding: [8, 3],
        labelBgBorderRadius: 8
      }));

    return { nodes: flowNodes, edges: flowEdges };
  }, [edges, nodes, selectedId]);

  return (
    <div className="concept-instance-chain-shell">
      <ReactFlow
        nodes={flow.nodes}
        edges={flow.edges}
        fitView
        fitViewOptions={{ padding: 0.1, maxZoom: 1 }}
        minZoom={0.4}
        maxZoom={1.2}
        nodesDraggable={false}
        nodesConnectable={false}
        elementsSelectable
        zoomOnDoubleClick={false}
        panOnDrag
        proOptions={{ hideAttribution: true }}
        onNodeClick={(_, node) => {
          if (!node.id.startsWith("header-")) {
            onSelect(node.id);
          }
        }}
      >
        <Background gap={22} size={1} color="rgba(255,255,255,0.06)" />
      </ReactFlow>
    </div>
  );
}
