import type { Metadata } from "next";
import { Suspense } from "react";
import DdpQueryContent from "../../components/ddp-query-content";
import QueryViewFallback from "../../components/query-view-fallback";
import RuntimeBanner from "../../components/runtime-banner";

export const metadata: Metadata = {
  title: "Deception Defense Platform | IntuitionLab",
  description: "Review deception resources, latest events, and incident queue state."
};

export default async function DdpServicePage() {
  return (
    <>
      <RuntimeBanner />
      <Suspense
        fallback={
          <QueryViewFallback
            title="Deception Defense Platform"
            description="Loading the filtered deception event stream and related queue context."
          />
        }
      >
        <DdpQueryContent mode="service" />
      </Suspense>
    </>
  );
}
