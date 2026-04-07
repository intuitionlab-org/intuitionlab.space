import type { Metadata } from "next";
import { Suspense } from "react";
import InsightsQueryContent from "../../../components/insights-query-content";
import QueryViewFallback from "../../../components/query-view-fallback";
import RuntimeBanner from "../../../components/runtime-banner";

export const metadata: Metadata = {
  title: "Insights Console | IntuitionLab",
  description: "Lightweight analytical console for the latest synced insight records."
};

export default async function InsightsConsolePage() {
  return (
    <>
      <RuntimeBanner />
      <Suspense
        fallback={
          <QueryViewFallback
            title="Insights Console"
            description="Loading the current console insight window and related operational context."
          />
        }
      >
        <InsightsQueryContent mode="console" />
      </Suspense>
    </>
  );
}
