"use client";

import {
  createContext,
  useCallback,
  startTransition,
  useContext,
  useEffect,
  useMemo,
  useState
} from "react";
import {
  emptyPlatformSummary,
  fetchPlatformSummary,
  type PlatformSummary,
  type PlatformSummaryPhase
} from "../../lib/platform-summary";

type PlatformSummaryContextValue = {
  phase: PlatformSummaryPhase;
  refresh: () => Promise<void>;
  summary: PlatformSummary;
};

const PlatformSummaryContext = createContext<PlatformSummaryContextValue | null>(null);

async function loadLiveSummary(
  setPhase: (phase: PlatformSummaryPhase) => void,
  setSummary: (updater: PlatformSummary | ((previous: PlatformSummary) => PlatformSummary)) => void
) {
  try {
    const nextSummary = await fetchPlatformSummary();
    startTransition(() => {
      setSummary(nextSummary);
      setPhase("live");
    });
  } catch {
    startTransition(() => {
      setPhase("degraded");
      setSummary((previous) => previous);
    });
  }
}

export function PlatformSummaryProvider({ children }: { children: React.ReactNode }) {
  const [summary, setSummary] = useState<PlatformSummary>(() => emptyPlatformSummary());
  const [phase, setPhase] = useState<PlatformSummaryPhase>("loading");
  const hasLiveSummaryEndpoint = Boolean(process.env.NEXT_PUBLIC_API_BASE_URL);

  const refresh = useCallback(async () => {
    if (!hasLiveSummaryEndpoint) {
      startTransition(() => {
        setPhase("degraded");
      });
      return;
    }
    await loadLiveSummary(setPhase, setSummary);
  }, [hasLiveSummaryEndpoint]);

  useEffect(() => {
    void refresh();
  }, [refresh]);

  const value = useMemo(
    () => ({
      phase,
      refresh,
      summary
    }),
    [phase, refresh, summary]
  );

  return (
    <PlatformSummaryContext.Provider value={value}>
      {children}
    </PlatformSummaryContext.Provider>
  );
}

export function usePlatformSummary() {
  const context = useContext(PlatformSummaryContext);
  if (!context) {
    throw new Error("usePlatformSummary must be used within PlatformSummaryProvider");
  }
  return context;
}
