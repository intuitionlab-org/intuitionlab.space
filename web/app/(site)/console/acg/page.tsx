import type { Metadata } from "next";
import { Suspense } from "react";
import AcgQueryContent from "../../../components/acg-query-content";
import QueryViewFallback from "../../../components/query-view-fallback";
import RuntimeBanner from "../../../components/runtime-banner";

export const metadata: Metadata = {
  title: "Gateway Console | IntuitionLab",
  description: "Lightweight operator view for gateway configs and upstream routing inventory."
};

export default async function AcgConsolePage() {
  return (
    <>
      <RuntimeBanner />
      <Suspense
        fallback={
          <QueryViewFallback
            title="Gateway Console"
            description="Loading the current upstream inventory window for the gateway console."
          />
        }
      >
        <AcgQueryContent mode="console" />
      </Suspense>
    </>
  );
}
