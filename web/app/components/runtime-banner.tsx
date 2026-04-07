"use client";

import { useLocale } from "./locale-provider";
import { usePlatformSummary } from "./platform-summary-provider";
import { Alert, AlertDescription, AlertTitle } from "./ui/alert";
import { Badge } from "./ui/badge";

export default function RuntimeBanner() {
  const { phase, summary } = usePlatformSummary();
  const { t } = useLocale();

  if (phase === "live" && summary.apiStatus === "ok" && !summary.partialFailure) {
    return null;
  }

  return (
    <Alert variant={phase === "loading" ? "default" : "warning"} className="runtime-banner space-y-2">
      <div className="flex flex-wrap gap-2">
        <Badge variant={phase === "loading" ? "outline" : "secondary"}>
          {t.runtimeBanner.warning}
        </Badge>
        <Badge variant="outline">
          {t.common.api} · {phase === "loading" ? t.common.loading : summary.apiStatus}
        </Badge>
      </div>
      <AlertTitle>
        {phase === "loading"
          ? t.runtimeBanner.loadingTitle
          : summary.apiStatus !== "ok"
            ? t.runtimeBanner.offlineTitle
            : t.runtimeBanner.partialTitle}
      </AlertTitle>
      <AlertDescription>
        {phase === "loading"
          ? t.runtimeBanner.loadingDescription
          : summary.apiStatus !== "ok"
            ? t.runtimeBanner.offlineDescription
            : t.runtimeBanner.partialDescription}
      </AlertDescription>
    </Alert>
  );
}
