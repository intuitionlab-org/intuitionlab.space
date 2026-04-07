import type { Metadata } from "next";
import { Suspense } from "react";
import AcgQueryContent from "../../components/acg-query-content";
import QueryViewFallback from "../../components/query-view-fallback";
import RuntimeBanner from "../../components/runtime-banner";

export const metadata: Metadata = {
  title: "Application Control Gateway | IntuitionLab",
  description: "Review managed gateway configs, upstream targets, and certificate-aware routing posture."
};

export default async function AcgServicePage() {
  return (
    <>
      <RuntimeBanner />
      <Suspense
        fallback={
          <QueryViewFallback
            title="Application Control Gateway"
            description="Loading the filtered gateway config inventory and related upstream context."
          />
        }
      >
        <AcgQueryContent mode="service" />
      </Suspense>
    </>
  );
}
