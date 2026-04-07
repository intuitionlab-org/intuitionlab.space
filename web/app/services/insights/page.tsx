import type { Metadata } from "next";
import { Suspense } from "react";
import InsightsQueryContent from "../../components/insights-query-content";
import QueryViewFallback from "../../components/query-view-fallback";
import RuntimeBanner from "../../components/runtime-banner";

export const metadata: Metadata = {
  title: "Operational Insights Service | IntuitionLab",
  description: "Inspect analytical records and the operational context shared across gateway and deception surfaces."
};

export default async function InsightsServicePage() {
  return (
    <>
      <RuntimeBanner />
      <Suspense
        fallback={
          <QueryViewFallback
            title="Operational Insights"
            description="Loading the filtered service-facing insight collection from the formal API."
          />
        }
      >
        <InsightsQueryContent mode="service" />
      </Suspense>
    </>
  );
}
