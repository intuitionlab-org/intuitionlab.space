import type { MetadataRoute } from "next";
import { loadInsights } from "../lib/insights";
import { getSiteUrl } from "../lib/site";

export const dynamic = "force-static";

export default async function sitemap(): Promise<MetadataRoute.Sitemap> {
  const insights = await loadInsights();
  const baseUrl = getSiteUrl();

  const staticRoutes: MetadataRoute.Sitemap = [
    "",
    "/services",
    "/services/acg",
    "/services/ddp",
    "/services/insights",
    "/insights",
    "/console",
    "/console/acg",
    "/console/ddp",
    "/console/insights"
  ].map((path) => ({
    url: `${baseUrl}${path}`,
    changeFrequency: "daily",
    priority: path === "" ? 1 : 0.7
  }));

  const insightAnchors: MetadataRoute.Sitemap = insights.map((insight) => ({
    url: `${baseUrl}/insights#insight-${insight.id}`,
    changeFrequency: "weekly",
    priority: 0.6
  }));

  return [...staticRoutes, ...insightAnchors];
}
