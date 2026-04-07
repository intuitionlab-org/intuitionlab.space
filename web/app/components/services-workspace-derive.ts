import type { PlatformSummary, PlatformSummaryPhase } from "@lib/platform-summary";
import type { CapabilityDefinition } from "./services-workspace-config";

export type ServicesMetric = {
  label: string;
  value: string;
};

export type ServicesFeedItem = {
  title: string;
  detail: string;
};

type BuildStateInput = {
  activeCapability: CapabilityDefinition | null;
  activeSectionTitle?: string | null;
  currentCapabilityLabel: string;
  currentSectionLabel: string;
  locale: "en" | "zh";
  phase: PlatformSummaryPhase;
  summary: PlatformSummary;
};

function loadingValue(locale: "en" | "zh") {
  return locale === "zh" ? "回补中" : "Hydrating";
}

export function buildQuickFacts({
  activeCapability,
  activeSectionTitle,
  currentCapabilityLabel,
  currentSectionLabel,
  locale,
  phase,
  summary
}: BuildStateInput): ServicesMetric[] {
  return [
    {
      label: currentCapabilityLabel,
      value: activeCapability?.label ?? (locale === "zh" ? "未展开" : "Collapsed")
    },
    {
      label: currentSectionLabel,
      value: activeSectionTitle ?? "—"
    },
    {
      label: locale === "zh" ? "运行态" : "Runtime",
      value: phase === "loading" ? loadingValue(locale) : summary.apiStatus
    }
  ];
}

export function buildActiveMetrics({
  activeCapability,
  activeSectionTitle,
  locale,
  phase,
  summary
}: Omit<BuildStateInput, "currentCapabilityLabel" | "currentSectionLabel">): ServicesMetric[] {
  const loading = loadingValue(locale);

  switch (activeCapability?.id) {
    case "policies":
      return [
        { label: locale === "zh" ? "策略对象" : "Policy objects", value: phase === "loading" ? loading : String(summary.acgConfigs.length) },
        { label: locale === "zh" ? "关联目标" : "Linked targets", value: phase === "loading" ? loading : String(summary.acgUpstreams.length) },
        { label: locale === "zh" ? "最近发布" : "Latest publish", value: summary.acgConfigs[0]?.name ?? (phase === "loading" ? loading : "—") }
      ];
    case "events":
      return [
        { label: locale === "zh" ? "事件总量" : "Event volume", value: phase === "loading" ? loading : String(summary.ddpEvents.length) },
        { label: locale === "zh" ? "事件单" : "Incidents", value: phase === "loading" ? loading : String(summary.ddpIncidents.length) },
        { label: locale === "zh" ? "最新事件" : "Latest event", value: summary.ddpEvents[0]?.title ?? (phase === "loading" ? loading : "—") }
      ];
    case "logs":
      return [
        { label: locale === "zh" ? "命中记录" : "Hit records", value: phase === "loading" ? loading : String(summary.ddpEvents.length) },
        { label: locale === "zh" ? "动作轨迹" : "Action traces", value: phase === "loading" ? loading : String(summary.acgConfigs.length + summary.ddpIncidents.length) },
        { label: locale === "zh" ? "审计焦点" : "Audit focus", value: activeSectionTitle ?? "—" }
      ];
    case "knowledge":
      return [
        { label: locale === "zh" ? "洞察记录" : "Insight records", value: phase === "loading" ? loading : String(summary.insights.length) },
        { label: locale === "zh" ? "最新洞察" : "Latest insight", value: summary.insights[0]?.title ?? (phase === "loading" ? loading : "—") },
        { label: locale === "zh" ? "可复用说明" : "Reusable explainers", value: locale === "zh" ? "已接入概念图与洞察" : "Concepts and insights connected" }
      ];
    case "settings":
      return [
        { label: locale === "zh" ? "运行状态" : "Runtime state", value: phase === "loading" ? loading : summary.apiStatus },
        { label: locale === "zh" ? "节点入口" : "Node entry", value: locale === "zh" ? "路径节点 + 云端节点" : "Path nodes + cloud node" },
        { label: locale === "zh" ? "共享状态" : "Shared state", value: locale === "zh" ? "已建立全局数据空间" : "Global data space" }
      ];
    case "overview":
    default:
      return [
        { label: locale === "zh" ? "策略对象" : "Policy objects", value: phase === "loading" ? loading : String(summary.acgConfigs.length) },
        { label: locale === "zh" ? "事件压力" : "Event pressure", value: phase === "loading" ? loading : String(summary.ddpEvents.length + summary.ddpIncidents.length) },
        { label: locale === "zh" ? "洞察记录" : "Insight records", value: phase === "loading" ? loading : String(summary.insights.length) }
      ];
  }
}

export function buildActiveFeed({
  activeCapability,
  locale,
  phase,
  summary
}: Omit<BuildStateInput, "currentCapabilityLabel" | "currentSectionLabel" | "activeSectionTitle">): ServicesFeedItem[] {
  const loadingItem = {
    title: locale === "zh" ? "正在回补运行态摘要" : "Hydrating runtime summary",
    detail: locale === "zh" ? "当前内容将在回补后自动刷新。" : "This panel will refresh after hydration."
  };

  switch (activeCapability?.id) {
    case "policies":
      return phase === "loading"
        ? [loadingItem]
        : summary.acgConfigs.slice(0, 4).map((config) => ({
            title: config.name,
            detail: `${config.host} · ${config.environment} · ${config.status}`
          }));
    case "events":
      return phase === "loading"
        ? [loadingItem]
        : summary.ddpEvents.slice(0, 4).map((event) => ({
            title: event.title,
            detail: `${event.attack_phase} · ${event.risk_level} · ${event.source_ip}`
          }));
    case "logs":
      return phase === "loading"
        ? [loadingItem]
        : [
            ...summary.ddpEvents.slice(0, 2).map((event) => ({
              title: locale === "zh" ? `命中：${event.title}` : `Hit: ${event.title}`,
              detail: event.observed_at
            })),
            ...summary.acgConfigs.slice(0, 2).map((config) => ({
              title: locale === "zh" ? `变更：${config.name}` : `Change: ${config.name}`,
              detail: config.created_at
            }))
          ];
    case "knowledge":
      return phase === "loading"
        ? [loadingItem]
        : summary.insights.slice(0, 4).map((insight) => ({
            title: insight.title,
            detail: insight.date
          }));
    case "settings":
      return [
        {
          title: locale === "zh" ? "节点接入" : "Node integration",
          detail: locale === "zh" ? "路径节点与云端节点在同一共享状态上工作。" : "Path nodes and the cloud node operate on the same shared state."
        },
        {
          title: locale === "zh" ? "运行参数" : "Runtime parameters",
          detail: locale === "zh" ? "后续将在这里承接真实运行配置。" : "This surface will later host real runtime configuration."
        }
      ];
    case "overview":
    default:
      return phase === "loading"
        ? [loadingItem]
        : [
            {
              title: locale === "zh" ? "策略面" : "Policy surface",
              detail:
                locale === "zh"
                  ? `${summary.acgConfigs.length} 个配置 / ${summary.acgUpstreams.length} 个目标`
                  : `${summary.acgConfigs.length} configs / ${summary.acgUpstreams.length} targets`
            },
            {
              title: locale === "zh" ? "事件面" : "Event surface",
              detail:
                locale === "zh"
                  ? `${summary.ddpEvents.length} 条事件 / ${summary.ddpIncidents.length} 条事件单`
                  : `${summary.ddpEvents.length} events / ${summary.ddpIncidents.length} incidents`
            },
            {
              title: locale === "zh" ? "知识面" : "Knowledge surface",
              detail:
                locale === "zh"
                  ? `${summary.insights.length} 条洞察已可复用`
                  : `${summary.insights.length} reusable insights`
            }
          ];
  }
}
