import type { Metadata } from "next";
import ConceptGraphViewer from "../../components/concept-graph-viewer";
import { fetchConceptGraph } from "@lib/concepts";

export const dynamic = "force-dynamic";

export const metadata: Metadata = {
  title: "互联网暴露治理概念图",
  description: "基于 SurrealDB 概念图数据的结构化概念浏览页。"
};

export default async function ConceptsPage() {
  try {
    const graph = await fetchConceptGraph();
    return <ConceptGraphViewer graph={graph} />;
  } catch (error) {
    return (
      <section className="card space-y-4">
        <p className="pill">Concept Graph</p>
        <h1 className="display">Concept graph unavailable</h1>
        <p className="text-lg muted max-w-3xl">
          当前 Next.js 页面无法连接 SurrealDB 概念图数据源。
        </p>
        <div className="subtle-panel text-sm text-text-muted">
          {error instanceof Error ? error.message : "Unknown error"}
        </div>
      </section>
    );
  }
}
