import type { Metadata } from "next";
import { Suspense } from "react";
import DdpQueryContent from "../../../components/ddp-query-content";
import QueryViewFallback from "../../../components/query-view-fallback";
import RuntimeBanner from "../../../components/runtime-banner";

export const metadata: Metadata = {
  title: "Deception Console | IntuitionLab",
  description: "Lightweight operator view for deception resources, latest events, and incident queue health."
};

export default async function DdpConsolePage() {
  return (
    <>
      <RuntimeBanner />
      <Suspense
        fallback={
          <QueryViewFallback
            title="Deception Console"
            description="Loading the current incident queue window and query-state filters."
          />
        }
      >
        <DdpQueryContent mode="console" />
      </Suspense>
    </>
  );
}
