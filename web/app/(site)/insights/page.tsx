import type { Metadata } from "next";
import { Suspense } from "react";
import InsightsQueryContent from "../../components/insights-query-content";
import QueryViewFallback from "../../components/query-view-fallback";
import RuntimeBanner from "../../components/runtime-banner";

export const metadata: Metadata = {
  title: "Insights | IntuitionLab",
  description: "Browse analytical records and operator-facing narratives from the formal IntuitionLab runtime."
};

export default async function InsightsPage() {
  return (
    <>
      <RuntimeBanner />
      <Suspense
        fallback={
          <QueryViewFallback
            title="Operational Insights"
            description="Loading the current insight index, active sort, and page window from the formal API."
          />
        }
      >
        <InsightsQueryContent mode="index" />
      </Suspense>
    </>
  );
}
