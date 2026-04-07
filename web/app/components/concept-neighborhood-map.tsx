"use client";

import {
  Background,
  Controls,
  MarkerType,
  Position,
  ReactFlow,
  type Edge,
  type Node
} from "@xyflow/react";
import { useMemo } from "react";
import type { ConceptGraphEdge, ConceptGraphNode } from "@lib/contracts";

type NeighborhoodProps = {
  nodes: ConceptGraphNode[];
  edges: ConceptGraphEdge[];
  selectedId: string;
  onSelect: (id: string) => void;
};

function edgeColor(kind: string) {
  switch (kind) {
    case "main_chain":
      return "#e86e6f";
    case "key_attribute":
      return "#59e0da";
    case "has_face":
    case "derives_face":
    case "contains_point":
      return "#88d66c";
    case "stix_reuse":
      return "#f0c674";
    default:
      return "#b6b4cc";
  }
}

export default function ConceptNeighborhoodMap({
  nodes,
  edges,
  selectedId,
  onSelect
}: NeighborhoodProps) {
  const lookup = useMemo(() => new Map(nodes.map((node) => [node.id, node])), [nodes]);

  const neighborhood = useMemo(() => {
    const center = lookup.get(selectedId);
    if (!center) {
      return { nodes: [] as Node[], edges: [] as Edge[] };
    }

    const incoming = edges.filter((edge) => edge.to === selectedId).slice(0, 8);
    const outgoing = edges.filter((edge) => edge.from === selectedId).slice(0, 8);

    const flowNodes: Node[] = [
      {
        id: center.id,
        position: { x: 280, y: 160 },
        data: { label: center.title },
        sourcePosition: Position.Right,
        targetPosition: Position.Left,
        draggable: false,
        selectable: true,
        style: {
          width: 220,
          borderRadius: 18,
          border: "1px solid rgba(232,110,111,0.5)",
          background: "rgba(232,110,111,0.14)",
          color: "#f7f2ff",
          padding: 16,
          fontSize: 14,
          fontWeight: 700
        }
      }
    ];

    const flowEdges: Edge[] = [];

    incoming.forEach((edge, index) => {
      const source = lookup.get(edge.from);
      if (!source) {
        return;
      }

      flowNodes.push({
        id: source.id,
        position: { x: 20, y: 30 + index * 88 },
        data: { label: source.title },
        sourcePosition: Position.Right,
        targetPosition: Position.Right,
        draggable: false,
        selectable: true,
        style: {
          width: 200,
          borderRadius: 16,
          border: "1px solid rgba(255,255,255,0.1)",
          background: "rgba(255,255,255,0.05)",
          color: "#f7f2ff",
          padding: 14,
          fontSize: 13,
          fontWeight: 600
        }
      });

      flowEdges.push({
        id: edge.id,
        source: source.id,
        target: center.id,
        label: edge.label,
        type: "smoothstep",
        markerEnd: { type: MarkerType.ArrowClosed, color: edgeColor(edge.kind) },
        style: { stroke: edgeColor(edge.kind), strokeWidth: 1.8 },
        labelStyle: { fill: "#d7d6e6", fontSize: 11, fontWeight: 600 },
        labelBgStyle: { fill: "rgba(5,5,16,0.92)" },
        labelBgPadding: [8, 3],
        labelBgBorderRadius: 8
      });
    });

    outgoing.forEach((edge, index) => {
      const target = lookup.get(edge.to);
      if (!target) {
        return;
      }

      flowNodes.push({
        id: target.id,
        position: { x: 560, y: 30 + index * 88 },
        data: { label: target.title },
        sourcePosition: Position.Left,
        targetPosition: Position.Left,
        draggable: false,
        selectable: true,
        style: {
          width: 200,
          borderRadius: 16,
          border: "1px solid rgba(255,255,255,0.1)",
          background: "rgba(255,255,255,0.05)",
          color: "#f7f2ff",
          padding: 14,
          fontSize: 13,
          fontWeight: 600
        }
      });

      flowEdges.push({
        id: `${edge.id}-out`,
        source: center.id,
        target: target.id,
        label: edge.label,
        type: "smoothstep",
        markerEnd: { type: MarkerType.ArrowClosed, color: edgeColor(edge.kind) },
        style: { stroke: edgeColor(edge.kind), strokeWidth: 1.8 },
        labelStyle: { fill: "#d7d6e6", fontSize: 11, fontWeight: 600 },
        labelBgStyle: { fill: "rgba(5,5,16,0.92)" },
        labelBgPadding: [8, 3],
        labelBgBorderRadius: 8
      });
    });

    return { nodes: flowNodes, edges: flowEdges };
  }, [edges, lookup, selectedId]);

  return (
    <div className="concept-neighborhood-shell">
      <ReactFlow
        nodes={neighborhood.nodes}
        edges={neighborhood.edges}
        fitView
        fitViewOptions={{ padding: 0.12, maxZoom: 1.08 }}
        minZoom={0.35}
        maxZoom={1.6}
        nodesDraggable={false}
        nodesConnectable={false}
        elementsSelectable
        zoomOnDoubleClick={false}
        proOptions={{ hideAttribution: true }}
        onNodeClick={(_, node) => onSelect(node.id)}
      >
        <Background gap={22} size={1} color="rgba(255,255,255,0.06)" />
        <Controls showInteractive={false} position="bottom-right" />
      </ReactFlow>
    </div>
  );
}
