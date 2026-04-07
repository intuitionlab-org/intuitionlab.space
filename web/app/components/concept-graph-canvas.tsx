"use client";

import {
  Background,
  Controls,
  Handle,
  MarkerType,
  MiniMap,
  Panel,
  Position,
  ReactFlow,
  type Edge,
  type Node,
  type NodeProps
} from "@xyflow/react";
import { useMemo } from "react";
import type { ConceptGraph, ConceptGraphEdge, ConceptGraphNode } from "@lib/contracts";
import { cn } from "@lib/utils";

type ConceptGraphCanvasProps = {
  graph: ConceptGraph;
  selectedId: string;
  onSelect: (id: string) => void;
};

type ConceptFlowNodeData = {
  kind: string;
  title: string;
  summary: string;
  pointName?: string | null;
  selected: boolean;
};

type ConceptFlowNode = Node<ConceptFlowNodeData, "concept">;
type NodeCoordinate = { x: number; y: number };
type HandleId = "left" | "right" | "top" | "bottom";

const NODE_LAYOUT: Record<string, NodeCoordinate> = {
  entry: { x: 40, y: 40 },
  grammar: { x: 340, y: 40 },
  physical: { x: 40, y: 250 },
  link: { x: 40, y: 440 },
  network: { x: 40, y: 630 },
  transport: { x: 40, y: 820 },
  application: { x: 360, y: 820 },
  business: { x: 360, y: 630 },
  interaction: { x: 360, y: 440 },
  scenario: { x: 700, y: 440 },
  norm: { x: 700, y: 250 },
  governance: { x: 700, y: 40 }
};

function nodePosition(node: ConceptGraphNode, index: number) {
  return NODE_LAYOUT[node.id] ?? { x: 40 + index * 260, y: 1040 };
}

function handlePair(from: NodeCoordinate, to: NodeCoordinate): {
  sourceHandle: HandleId;
  targetHandle: HandleId;
} {
  const dx = to.x - from.x;
  const dy = to.y - from.y;

  if (Math.abs(dx) >= Math.abs(dy)) {
    return dx >= 0
      ? { sourceHandle: "right", targetHandle: "left" }
      : { sourceHandle: "left", targetHandle: "right" };
  }

  return dy >= 0
    ? { sourceHandle: "bottom", targetHandle: "top" }
    : { sourceHandle: "top", targetHandle: "bottom" };
}

function edgeColor(edge: ConceptGraphEdge) {
  return edge.kind === "main_chain" ? "#e86e6f" : "#59e0da";
}

function ConceptFlowCard({ data }: NodeProps<ConceptFlowNode>) {
  return (
    <div
      className={cn(
        "w-[216px] rounded-[1.15rem] border p-4 shadow-[0_16px_40px_rgba(0,0,0,0.22)] transition-all",
        data.selected
          ? "border-accent/60 bg-[rgba(232,110,111,0.16)]"
          : "border-white/10 bg-[rgba(12,12,24,0.9)]"
      )}
    >
      <Handle
        id="top"
        type="target"
        position={Position.Top}
        className="!h-3 !w-3 !border !border-white/15 !bg-[rgba(89,224,218,0.95)] !opacity-0"
      />
      <Handle
        id="left"
        type="target"
        position={Position.Left}
        className="!h-3 !w-3 !border !border-white/15 !bg-[rgba(89,224,218,0.95)] !opacity-0"
      />
      <div className="text-[0.68rem] uppercase tracking-[0.16rem] text-text-muted">{data.kind}</div>
      <div className="mt-2 text-lg font-semibold text-text-primary">{data.title}</div>
      {data.pointName ? (
        <div className="mt-3 inline-flex rounded-full border border-white/10 px-3 py-1 text-[0.72rem] uppercase tracking-[0.12rem] text-accent-2">
          {data.pointName}
        </div>
      ) : null}
      <Handle
        id="right"
        type="source"
        position={Position.Right}
        className="!h-3 !w-3 !border !border-white/15 !bg-[rgba(232,110,111,0.95)] !opacity-0"
      />
      <Handle
        id="bottom"
        type="source"
        position={Position.Bottom}
        className="!h-3 !w-3 !border !border-white/15 !bg-[rgba(232,110,111,0.95)] !opacity-0"
      />
    </div>
  );
}

const nodeTypes = {
  concept: ConceptFlowCard
};

function flowNodes(graph: ConceptGraph, selectedId: string): ConceptFlowNode[] {
  const ordered = [...graph.nodes].sort((left, right) => left.sort - right.sort);

  return ordered.map((node, index) => ({
    id: node.id,
    type: "concept",
    draggable: false,
    selectable: true,
    position: nodePosition(node, index),
    data: {
      kind: node.kind,
      title: node.title,
      summary: node.summary,
      pointName: node.point_name,
      selected: node.id === selectedId
    }
  }));
}

function flowEdges(graph: ConceptGraph, selectedId: string): Edge[] {
  const positions = new Map(
    [...graph.nodes]
      .sort((left, right) => left.sort - right.sort)
      .map((node, index) => [node.id, nodePosition(node, index)] as const)
  );

  return graph.edges.map((edge) => {
    const color = edgeColor(edge);
    const isFocused = edge.from === selectedId || edge.to === selectedId;
    const from = positions.get(edge.from);
    const to = positions.get(edge.to);
    const { sourceHandle, targetHandle } =
      from && to
        ? handlePair(from, to)
        : { sourceHandle: "right" as const, targetHandle: "left" as const };

    return {
      id: edge.id,
      source: edge.from,
      target: edge.to,
      sourceHandle,
      targetHandle,
      type: "smoothstep",
      animated: edge.kind === "main_chain",
      label: edge.label,
      markerEnd: {
        type: MarkerType.ArrowClosed,
        color
      },
      style: {
        stroke: color,
        strokeWidth: edge.kind === "main_chain" ? 2.6 : 1.8,
        opacity: selectedId ? (isFocused ? 1 : 0.32) : 1
      },
      labelStyle: {
        fill: "#d5d4e7",
        fontSize: 12,
        fontWeight: 600
      },
      labelBgStyle: {
        fill: "rgba(5, 5, 16, 0.9)"
      },
      labelBgPadding: [8, 4],
      labelBgBorderRadius: 8
    };
  });
}

export default function ConceptGraphCanvas({
  graph,
  selectedId,
  onSelect
}: ConceptGraphCanvasProps) {
  const nodes = useMemo(() => flowNodes(graph, selectedId), [graph, selectedId]);
  const edges = useMemo(() => flowEdges(graph, selectedId), [graph, selectedId]);

  return (
    <div className="concept-flow-shell">
      <ReactFlow
        nodes={nodes}
        edges={edges}
        nodeTypes={nodeTypes}
        fitView
        fitViewOptions={{ padding: 0.08, maxZoom: 1 }}
        minZoom={0.25}
        maxZoom={1.6}
        nodesDraggable={false}
        nodesConnectable={false}
        elementsSelectable
        zoomOnDoubleClick={false}
        proOptions={{ hideAttribution: true }}
        onNodeClick={(_, node) => onSelect(node.id)}
      >
        <Background gap={22} size={1} color="rgba(255,255,255,0.08)" />
        <MiniMap
          pannable
          zoomable
          nodeStrokeWidth={3}
          maskColor="rgba(5, 5, 16, 0.7)"
          nodeColor={(node) => (node.id === selectedId ? "#e86e6f" : "#59e0da")}
        />
        <Controls showInteractive={false} position="bottom-right" />
        <Panel position="top-right">
          <div className="rounded-2xl border border-white/10 bg-[rgba(10,10,20,0.84)] px-4 py-3 text-xs uppercase tracking-[0.14rem] text-text-muted shadow-[0_18px_48px_rgba(0,0,0,0.35)]">
            <div className="flex items-center gap-2">
              <span className="inline-block h-2.5 w-2.5 rounded-full bg-accent" />
              主链关系
            </div>
            <div className="mt-2 flex items-center gap-2">
              <span className="inline-block h-2.5 w-2.5 rounded-full bg-accent-2" />
              辅助关系
            </div>
          </div>
        </Panel>
      </ReactFlow>
    </div>
  );
}
