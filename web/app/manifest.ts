import type { MetadataRoute } from "next";
import { getSiteUrl, siteConfig } from "../lib/site";

export const dynamic = "force-static";

export default function manifest(): MetadataRoute.Manifest {
  return {
    name: siteConfig.name,
    short_name: "IntuitionLab",
    description: siteConfig.description,
    start_url: "/",
    display: "standalone",
    background_color: "#050510",
    theme_color: "#050510",
    icons: [],
    id: getSiteUrl()
  };
}
