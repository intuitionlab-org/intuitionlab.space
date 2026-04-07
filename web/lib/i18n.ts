export const locales = ["en", "zh"] as const;

export type Locale = (typeof locales)[number];

type TranslationShape = {
  acg: {
    activeFilter: string;
    allStatuses: string;
    allZones: string;
    consoleTitle: string;
    consoleDescription: string;
    filteredConfigs: string;
    latestConfig: string;
    matchingConfigs: string;
    matchingUpstreams: string;
    noGatewayConfigYet: string;
    noGatewayConfigs: string;
    noUpstreams: string;
    openConsole: string;
    serviceDescription: string;
    serviceTitle: string;
    status: string;
    upstreamTargets: string;
    upstreams: string;
    zone: string;
  };
  common: {
    activeSort: string;
    api: string;
    backToConsole: string;
    backToServices: string;
    currentPage: string;
    degraded: string;
    live: string;
    loading: string;
    matchingIncidents: string;
    next: string;
    openConsole: string;
    openInsightsIndex: string;
    pageState: string;
    pageStatus: (current: number, total: number, items: number) => string;
    pageSize: string;
    previous: string;
    queryState: string;
    reviewServices: string;
    summary: string;
  };
  consoleIndex: {
    badge: (phase: string) => string;
    deceptionQueue: string;
    deceptionQueueSummary: string;
    gatewayPosture: string;
    gatewayPostureSummary: string;
    insightExport: string;
    insightExportSummary: string;
    noEventYet: string;
    noInsightRecords: string;
    recentInsights: string;
    subtitle: string;
    syncPending: string;
    title: string;
    latestDeceptionEvents: string;
    hydratingInsights: string;
    hydratingEvents: string;
  };
  ddp: {
    consoleDescription: string;
    consoleTitle: string;
    filteredEvents: string;
    incidents: string;
    incidentQueue: string;
    loadingEvents: string;
    loadingIncidents: string;
    matchingEvents: string;
    matchingIncidents: string;
    noEvents: string;
    noIncidents: string;
    openConsole: string;
    pageSize: string;
    resources: string;
    risk: string;
    serviceDescription: string;
    serviceTitle: string;
    status: string;
    verdict: string;
  };
  footer: {
    formalRoutes: string;
    formalStack: string;
    operatorHints: string;
    operatorHintsText: string;
    routesText: string;
    stackText: string;
  };
  home: {
    continuityDetail: string;
    continuityPath: string;
    continuityTitle: string;
    data: (partial: boolean) => string;
    deception: string;
    deceptionActivity: string;
    fabricCloudDetail: string;
    fabricCloudTitle: string;
    fabricEdgeDetail: (count: string) => string;
    fabricEdgeTitle: string;
    fabricSpaceDetail: string;
    fabricSpaceTitle: string;
    featureDeceptionDetail: (events: string, incidents: string) => string;
    featureDeceptionTitle: (resources: string) => string;
    featureGatewayDetail: (upstreams: string) => string;
    featureGatewayTitle: (configs: string) => string;
    featureInsightsDetail: (latest: string, phase: string) => string;
    featureInsightsTitle: (count: string) => string;
    gateway: string;
    gatewayObjects: string;
    heroBadge: string;
    heroDescription: string;
    heroTitle: string;
    hydratingSummary: string;
    insights: string;
    laneControlDetail: string;
    laneControlTitle: string;
    laneInsightDetail: string;
    laneInsightTitle: string;
    laneTraceDetail: string;
    laneTraceTitle: string;
    latestInsight: string;
    proofDistributedDetail: string;
    proofDistributedTitle: string;
    proofEventsDetail: string;
    proofEventsTitle: string;
    proofPolicyDetail: string;
    proofPolicyTitle: string;
    proofTraceDetail: string;
    proofTraceTitle: string;
    productSurface: string;
    waitingForAnalytics: string;
  };
  insights: {
    consoleDescription: string;
    currentPage: string;
    indexDescription: string;
    indexTitle: string;
    loadingRecords: string;
    matchingRecords: string;
    noRecords: string;
    openConsole: string;
    openInsightsIndex: string;
    relatedIncidents: string;
    serviceDescription: string;
    serviceSharedContext: string;
    sortField: string;
    title: string;
  };
  nav: {
    concepts: string;
    console: string;
    home: string;
    insights: string;
    language: string;
    productSurface: string;
    services: string;
  };
  notFound: {
    browseInsights: string;
    browseServices: string;
    goHome: string;
    openConsole: string;
    routeNotFound: string;
    subtitle: string;
    title: string;
  };
  runtimeBanner: {
    loadingDescription: string;
    loadingTitle: string;
    offlineDescription: string;
    offlineTitle: string;
    partialDescription: string;
    partialTitle: string;
    warning: string;
  };
  servicesIndex: {
    acgDetail: string;
    analyticsStoreEmpty: string;
    beta: string;
    checking: string;
    deceptionDetail: string;
    gatewayConfigs: string;
    hydrating: string;
    insightDetail: string;
    insightRecords: string;
    latestEvent: string;
    latestInsight: string;
    latestUpstream: string;
    live: string;
    loading: string;
    noEventYet: string;
    noUpstreamYet: string;
    preview: string;
    subtitle: string;
    sync: string;
    title: string;
  };
};

export const translations: Record<Locale, TranslationShape> = {
  en: {
    acg: {
      activeFilter: "active filter",
      allStatuses: "all statuses",
      allZones: "all zones",
      consoleDescription:
        "Lightweight operator view for managed gateway configs, upstream routing inventory, and latest exposed entry posture.",
      consoleTitle: "Gateway Console",
      filteredConfigs: "filtered configs",
      latestConfig: "latest config",
      matchingConfigs: "matching configs",
      matchingUpstreams: "matching upstreams",
      noGatewayConfigYet: "no gateway config yet",
      noGatewayConfigs: "No gateway configs are available yet.",
      noUpstreams: "No upstream targets are available yet.",
      openConsole: "open acg console",
      serviceDescription:
        "The gateway surface exposes managed entry configs, upstream targets, and certificate-aware routing posture through the formal HTTP carrier.",
      serviceTitle: "Application Control Gateway",
      status: "status",
      upstreamTargets: "upstream targets",
      upstreams: "upstreams",
      zone: "zone"
    },
    common: {
      activeSort: "active sort",
      api: "api",
      backToConsole: "back to console",
      backToServices: "back to services",
      currentPage: "current page",
      degraded: "degraded",
      live: "live",
      loading: "loading",
      matchingIncidents: "matching incidents",
      next: "next",
      openConsole: "Open console",
      openInsightsIndex: "open insights index",
      pageState: "page state",
      pageStatus: (current, total, items) => `Page ${current} of ${Math.max(total, 1)} · ${items} matching records`,
      pageSize: "page size",
      previous: "previous",
      queryState: "query state",
      reviewServices: "Review services",
      summary: "summary"
    },
    consoleIndex: {
      badge: (phase) => `Operations console · ${phase}`,
      deceptionQueue: "Deception queue",
      deceptionQueueSummary: "DDP resources, live events, and incident queue counts from the shared API.",
      gatewayPosture: "Gateway posture",
      gatewayPostureSummary: "ACG configuration and upstream inventory currently visible to the formal web runtime.",
      hydratingEvents: "Hydrating event stream...",
      hydratingInsights: "Hydrating insight records...",
      insightExport: "Insight export",
      insightExportSummary: "Analytical records available for operators, review workflows, and desktop reuse.",
      latestDeceptionEvents: "latest deception events",
      noEventYet: "no event yet",
      noInsightRecords: "No insight records are available yet.",
      recentInsights: "recent insights",
      subtitle:
        "This surface is intentionally lighter than the eventual full console. It consumes the same `axum` API and refreshes its pulse after runtime hydration.",
      syncPending: "sync pending",
      title: "Tangible operational visibility sourced from the formal API runtime."
    },
    ddp: {
      consoleDescription:
        "Lightweight operator view for deception resources, latest events, and incident queue health.",
      consoleTitle: "Deception Console",
      filteredEvents: "filtered events",
      incidents: "incidents",
      incidentQueue: "incident queue",
      loadingEvents: "Loading deception events...",
      loadingIncidents: "Loading incidents...",
      matchingEvents: "matching events",
      matchingIncidents: "matching incidents",
      noEvents: "No deception events are available yet.",
      noIncidents: "No incidents are currently queued.",
      openConsole: "open ddp console",
      pageSize: "page size",
      resources: "resources",
      risk: "risk",
      serviceDescription:
        "The deception surface exposes resource inventory, live event flow, and incident queue state through the same shared backend contract.",
      serviceTitle: "Deception Defense Platform",
      status: "status",
      verdict: "verdict"
    },
    footer: {
      formalRoutes: "formal routes",
      formalStack: "formal stack",
      operatorHints: "operator hints",
      operatorHintsText:
        "Use `npm run check:platform` for the fast path and `npm run smoke:api:live` against an already running API.",
      routesText: "home · services · insights · console · robots · sitemap",
      stackText: "core · api · http(axum) · web(next.js) · desktop(tauri packaging) · ffi"
    },
    home: {
      continuityDetail:
        "From the website entry, operators should understand the system shape, move into the capability shell, and continue into the console without losing context.",
      continuityPath: "Website entry → Capability shell → Console workspace",
      continuityTitle: "Continuity",
      data: (partial) => `data · ${partial ? "partial" : "synced"}`,
      deception: "deception",
      deceptionActivity: "deception activity",
      fabricCloudDetail:
        "A cloud application node joins the same distributed network, publishes strategy, subscribes to events, and exposes the operating surface.",
      fabricCloudTitle: "Cloud node",
      fabricEdgeDetail: (count) =>
        `${count} visible records hint at the path-side Linux and Windows nodes that can observe or act on traffic.`,
      fabricEdgeTitle: "Path nodes",
      fabricSpaceDetail:
        "Every node reads and writes a shared global data space so policy, events, logs, and context do not stay trapped on one host.",
      fabricSpaceTitle: "Global data space",
      featureDeceptionDetail: (events, incidents) =>
        `${events} events and ${incidents} incidents are currently available for review.`,
      featureDeceptionTitle: (resources) => `${resources} deception resources online`,
      featureGatewayDetail: (upstreams) =>
        `${upstreams} upstream targets are currently visible through the formal API.`,
      featureGatewayTitle: (configs) => `${configs} managed gateway configs`,
      featureInsightsDetail: (latest, phase) =>
        latest ||
        (phase === "loading"
          ? "Hydrating runtime summary from the formal API."
          : "Operational insights are reachable through the shared contract and can feed both web and desktop surfaces."),
      featureInsightsTitle: (count) => `${count} insight records synced`,
      gateway: "gateway",
      gatewayObjects: "gateway objects",
      heroBadge: "Distributed access governance",
      heroDescription:
        "IntuitionLab combines path-side software nodes, a shared global data space, and a cloud operating node into one formal system surface for control, observation, and traceability.",
      heroTitle:
        "Bring path-side control, event visibility, and traceable records into one formal entry surface.",
      hydratingSummary: "hydrating summary",
      insights: "insights",
      laneControlDetail:
        "Define, publish, and review policy in a shared state space instead of letting control stay trapped in a single host or single gateway.",
      laneControlTitle: "Control and policy",
      laneInsightDetail:
        "Keep a clean path from the website entry into the capability shell and then into deeper operating flows.",
      laneInsightTitle: "Entry and continuation",
      laneTraceDetail:
        "Keep logs, events, and action history available for replay, explanation, and accountability rather than scattering them across local files.",
      laneTraceTitle: "Observation and traceability",
      latestInsight: "latest insight",
      proofDistributedDetail: "Path nodes and the cloud application read the same global state rather than acting as isolated tools.",
      proofDistributedTitle: "Distributed by default",
      proofEventsDetail: "Event visibility and subscriptions are available from one connected runtime surface.",
      proofEventsTitle: "Event visibility",
      proofPolicyDetail: "Policies can be authored, applied, and reviewed against shared state.",
      proofPolicyTitle: "Policy execution",
      proofTraceDetail: "Logs and action history stay available as traceable records rather than disappearing into local output.",
      proofTraceTitle: "Traceable records",
      productSurface: "Product surface · web",
      waitingForAnalytics: "waiting for analytics sync"
    },
    insights: {
      consoleDescription:
        "Lightweight analytical console for the latest synced records and the operational context they summarize across gateway and deception surfaces.",
      currentPage: "current page",
      indexDescription:
        "Review the analytical records surfaced by the formal API and use them to move between gateway, deception, and lightweight console workflows.",
      indexTitle: "Operational Insights",
      loadingRecords: "Loading analytical records...",
      matchingRecords: "matching records",
      noRecords: "No analytical records are available yet.",
      openConsole: "open console",
      openInsightsIndex: "open insights index",
      relatedIncidents: "related incidents",
      serviceDescription:
        "This surface packages recent analytical records into operator-facing narratives that can be reused by the web front-end, the desktop shell, and any external host that consumes the formal API.",
      serviceSharedContext: "shared context",
      sortField: "sort field",
      title: "Operational Insights"
    },
    nav: {
      concepts: "Concepts",
      console: "Console",
      home: "Home",
      insights: "Insights",
      language: "Language",
      productSurface: "product surface",
      services: "Services"
    },
    notFound: {
      browseInsights: "browse insights",
      browseServices: "browse services",
      goHome: "go home",
      openConsole: "open console",
      routeNotFound: "route not found",
      subtitle:
        "The current platform exposes a compact public surface: service pages, insights, and lightweight console views. Use one of the links below to return to a valid route.",
      title: "This route is outside the formal product surface."
    },
    runtimeBanner: {
      loadingDescription:
        "Static-exported pages start from a neutral shell and reconnect to the live platform state after hydration.",
      loadingTitle: "Hydrating platform summary from the formal API.",
      offlineDescription:
        "Check `API_BASE_URL` / `NEXT_PUBLIC_API_BASE_URL`, or verify the backend with `npm run doctor:platform`.",
      offlineTitle: "Formal API is currently unreachable from this web runtime.",
      partialDescription:
        "Check `API_BASE_URL` / `NEXT_PUBLIC_API_BASE_URL`, or verify the backend with `npm run doctor:platform`.",
      partialTitle: "The web runtime can reach the API, but part of the summary data is unavailable.",
      warning: "runtime warning"
    },
    servicesIndex: {
      acgDetail: "Manage upstream targets, certificates, and adaptive routing policies through the shared contract.",
      analyticsStoreEmpty: "analytics store is still empty",
      beta: "Beta",
      checking: "Checking",
      deceptionDetail:
        "Design deceptive environments, configure sensors, and collect threat telemetry through the same backend surface.",
      gatewayConfigs: "gateway configs",
      hydrating: "hydrating",
      insightDetail:
        "Visualize analytical records and export operator-facing narratives from the formal platform runtime.",
      insightRecords: "insight records",
      latestEvent: "latest event",
      latestInsight: "latest insight",
      latestUpstream: "latest upstream",
      live: "Live",
      loading: "Loading",
      noEventYet: "no event yet",
      noUpstreamYet: "no upstream target yet",
      preview: "Preview",
      subtitle: "Choose the surface you need to configure and observe.",
      sync: "Syncing",
      title: "Services"
    }
  },
  zh: {
    acg: {
      activeFilter: "当前筛选",
      allStatuses: "全部状态",
      allZones: "全部区域",
      consoleDescription: "用于查看网关配置、上游路由资产与当前暴露状态的轻量控制台。",
      consoleTitle: "网关控制台",
      filteredConfigs: "筛选后的配置",
      latestConfig: "最新配置",
      matchingConfigs: "匹配配置数",
      matchingUpstreams: "匹配上游数",
      noGatewayConfigYet: "暂时还没有网关配置",
      noGatewayConfigs: "当前没有可用的网关配置。",
      noUpstreams: "当前没有可用的上游目标。",
      openConsole: "打开 ACG 控制台",
      serviceDescription: "网关面通过正式 HTTP carrier 暴露受管入口配置、上游目标和证书感知路由状态。",
      serviceTitle: "应用控制网关",
      status: "状态",
      upstreamTargets: "上游目标",
      upstreams: "上游数",
      zone: "区域"
    },
    common: {
      activeSort: "当前排序",
      api: "接口",
      backToConsole: "返回控制台",
      backToServices: "返回服务页",
      currentPage: "当前页",
      degraded: "降级",
      live: "实时",
      loading: "加载中",
      matchingIncidents: "匹配事件单数",
      next: "下一页",
      openConsole: "打开控制台",
      openInsightsIndex: "打开洞察索引",
      pageState: "分页状态",
      pageStatus: (current, total, items) => `第 ${current} / ${Math.max(total, 1)} 页 · 当前匹配 ${items} 条`,
      pageSize: "每页数量",
      previous: "上一页",
      queryState: "查询状态",
      reviewServices: "查看服务",
      summary: "摘要"
    },
    consoleIndex: {
      badge: (phase) => `运营控制台 · ${phase === "loading" ? "加载中" : phase === "live" ? "实时" : "降级"}`,
      deceptionQueue: "诱骗队列",
      deceptionQueueSummary: "来自共享 API 的 DDP 资源、实时事件和事件单队列计数。",
      gatewayPosture: "网关态势",
      gatewayPostureSummary: "当前正式 Web 运行时可见的 ACG 配置与上游库存。",
      hydratingEvents: "正在回补事件流...",
      hydratingInsights: "正在回补洞察记录...",
      insightExport: "洞察导出",
      insightExportSummary: "可供操作员、复盘流程和桌面复用的分析记录。",
      latestDeceptionEvents: "最新诱骗事件",
      noEventYet: "暂时还没有事件",
      noInsightRecords: "当前没有洞察记录。",
      recentInsights: "最新洞察",
      subtitle: "这个页面刻意保持轻量，但会在 hydration 后回补正式 API 的实时脉搏。",
      syncPending: "等待同步",
      title: "来自正式 API 运行时的可操作态势视图。"
    },
    ddp: {
      consoleDescription: "用于查看诱骗资源、最新事件和事件单健康度的轻量控制台。",
      consoleTitle: "诱骗控制台",
      filteredEvents: "筛选后的事件",
      incidents: "事件单",
      incidentQueue: "事件单队列",
      loadingEvents: "正在加载诱骗事件...",
      loadingIncidents: "正在加载事件单...",
      matchingEvents: "匹配事件数",
      matchingIncidents: "匹配事件单数",
      noEvents: "当前没有诱骗事件。",
      noIncidents: "当前没有排队中的事件单。",
      openConsole: "打开 DDP 控制台",
      pageSize: "每页数量",
      resources: "资源",
      risk: "风险级别",
      serviceDescription: "诱骗面通过同一条共享后端边界暴露资源库存、实时事件流和事件单状态。",
      serviceTitle: "诱骗防御平台",
      status: "状态",
      verdict: "结论"
    },
    footer: {
      formalRoutes: "正式路由",
      formalStack: "正式栈",
      operatorHints: "操作提示",
      operatorHintsText: "优先用 `npm run check:platform` 快速检查；若 API 已在别处运行，可用 `npm run smoke:api:live` 直接验证。",
      routesText: "首页 · 服务 · 洞察 · 控制台 · robots · sitemap",
      stackText: "core · api · http(axum) · web(next.js) · desktop(tauri packaging) · ffi"
    },
    home: {
      continuityDetail:
        "用户应当能从官网入口理解这套系统，再自然进入能力工作台，最后进入更深的控制台流程，而不会在页面切换时失去上下文。",
      continuityPath: "官网入口 → 能力工作台 → 控制台工作区",
      continuityTitle: "入口续接",
      data: (partial) => `数据 · ${partial ? "部分可用" : "已同步"}`,
      deception: "诱骗",
      deceptionActivity: "诱骗活动",
      fabricCloudDetail:
        "云端应用节点加入同一个分布式网络，在同一全局数据空间上执行策略下发、事件订阅与系统入口承接。",
      fabricCloudTitle: "云端节点",
      fabricEdgeDetail: (count) =>
        `当前可见的 ${count} 条记录对应运行在 Linux 与 Windows 路径侧的数据面节点，它们负责看见和作用于经过路径的流量。`,
      fabricEdgeTitle: "路径节点",
      fabricSpaceDetail:
        "所有节点共同读写一个全局数据空间，使策略、事件、日志与上下文不再停留在某一台机器内部。",
      fabricSpaceTitle: "全局数据空间",
      featureDeceptionDetail: (events, incidents) => `当前可复核 ${events} 条事件与 ${incidents} 条事件单。`,
      featureDeceptionTitle: (resources) => `${resources} 个诱骗资源在线`,
      featureGatewayDetail: (upstreams) => `当前正式 API 可见 ${upstreams} 个上游目标。`,
      featureGatewayTitle: (configs) => `${configs} 个受管网关配置`,
      featureInsightsDetail: (latest, phase) =>
        latest ||
        (phase === "loading"
          ? "正在从正式 API 回补运行期摘要。"
          : "运营洞察可以通过共享 contract 同时喂给 Web 与桌面形态。"),
      featureInsightsTitle: (count) => `${count} 条洞察已同步`,
      gateway: "网关",
      gatewayObjects: "网关对象",
      heroBadge: "分布式接入治理系统",
      heroDescription:
        "IntuitionLab 由路径侧软件节点、全局共享数据空间和云端运营节点共同组成，把控制、观测与可追溯记录收进同一个正式系统入口。",
      heroTitle: "把路径上的控制、事件可见与可追溯记录，收进同一个正式入口。",
      hydratingSummary: "正在回补摘要",
      insights: "洞察",
      laneControlDetail:
        "策略不应只存在于单个网关或单个主机里，而应在共享状态上被定义、发布、审阅和持续收敛。",
      laneControlTitle: "控制与策略",
      laneInsightDetail:
        "官网不是控制台替身，而是正式入口。用户应能从这里进入能力工作台，再进入更深的操作流程。",
      laneInsightTitle: "进入与续接",
      laneTraceDetail:
        "事件、日志和动作历史必须能够被持续留存、解释和回看，而不是分散在本地文件或孤立节点上。",
      laneTraceTitle: "观测与追溯",
      latestInsight: "最新洞察",
      proofDistributedDetail: "路径节点与云端应用共同读写同一全局状态，而不是各自成为孤立工具。",
      proofDistributedTitle: "天然分布式",
      proofEventsDetail: "事件订阅与工作流不需要在多个系统之间手工拼接。",
      proofEventsTitle: "事件可见",
      proofPolicyDetail: "策略可以在共享状态上定义、执行、校验和回看。",
      proofPolicyTitle: "策略可执行",
      proofTraceDetail: "日志和动作历史保留为可追溯记录，而不是仅仅停留在原始输出中。",
      proofTraceTitle: "记录可追溯",
      productSurface: "产品前端 · Web",
      waitingForAnalytics: "等待分析同步"
    },
    insights: {
      consoleDescription: "用于查看最新同步记录及其网关/诱骗上下文的轻量分析控制台。",
      currentPage: "当前页",
      indexDescription:
        "查看正式 API 暴露的分析记录，并在网关、诱骗与轻量控制台工作流之间切换。",
      indexTitle: "运营洞察",
      loadingRecords: "正在加载分析记录...",
      matchingRecords: "匹配记录数",
      noRecords: "当前还没有分析记录。",
      openConsole: "打开控制台",
      openInsightsIndex: "打开洞察索引",
      relatedIncidents: "相关事件单",
      serviceDescription:
        "这个页面把最近分析记录包装成面向操作员的叙事，可被 Web、桌面壳和任何消费正式 API 的宿主复用。",
      serviceSharedContext: "共享上下文",
      sortField: "排序字段",
      title: "运营洞察"
    },
    nav: {
      concepts: "概念图",
      console: "控制台",
      home: "首页",
      insights: "洞察",
      language: "语言",
      productSurface: "产品前端",
      services: "服务"
    },
    notFound: {
      browseInsights: "查看洞察",
      browseServices: "查看服务",
      goHome: "返回首页",
      openConsole: "打开控制台",
      routeNotFound: "路由不存在",
      subtitle: "当前正式产品面只暴露服务页、洞察页和轻量控制台。请从下面的入口返回有效路由。",
      title: "这个路由不在当前正式产品面内。"
    },
    runtimeBanner: {
      loadingDescription: "静态导出的页面会先显示中性壳层，再在 hydration 后回连到 live 平台状态。",
      loadingTitle: "正在从正式 API 回补平台摘要。",
      offlineDescription: "请检查 `API_BASE_URL` / `NEXT_PUBLIC_API_BASE_URL`，或用 `npm run doctor:platform` 校验后端。",
      offlineTitle: "当前 Web 运行时无法连接正式 API。",
      partialDescription: "请检查 `API_BASE_URL` / `NEXT_PUBLIC_API_BASE_URL`，或用 `npm run doctor:platform` 校验后端。",
      partialTitle: "Web 运行时可以访问 API，但部分摘要数据当前不可用。",
      warning: "运行时告警"
    },
    servicesIndex: {
      acgDetail: "通过共享 contract 管理上游目标、证书和自适应路由策略。",
      analyticsStoreEmpty: "分析存储当前为空",
      beta: "测试中",
      checking: "检查中",
      deceptionDetail: "通过同一条后端边界设计诱骗环境、配置探针并收集威胁遥测。",
      gatewayConfigs: "网关配置",
      hydrating: "回补中",
      insightDetail: "从正式平台运行时可视化分析记录，并导出面向操作员的叙事。",
      insightRecords: "洞察记录",
      latestEvent: "最新事件",
      latestInsight: "最新洞察",
      latestUpstream: "最新上游",
      live: "在线",
      loading: "加载中",
      noEventYet: "暂时还没有事件",
      noUpstreamYet: "暂时还没有上游目标",
      preview: "预览中",
      subtitle: "选择你要配置和观察的产品面。",
      sync: "同步中",
      title: "服务"
    }
  }
};

type DomainMap = Record<string, string>;

const domainTranslations: Record<Locale, Record<string, DomainMap>> = {
  en: {
    acgStatus: { ready: "ready", draft: "draft", disabled: "disabled" },
    acgEnvironment: { production: "production", staging: "staging", testing: "testing" },
    acgZone: { partner: "partner", internal: "internal", public_cloud: "public cloud" },
    ddpRisk: { high: "high", medium: "medium", low: "low" },
    ddpEventStatus: { open: "open", investigating: "investigating", closed: "closed" },
    ddpIncidentStatus: { new: "new", triaging: "triaging", resolved: "resolved" },
    ddpVerdict: { unknown: "unknown", malicious: "malicious", benign: "benign" },
    ddpAttackPhase: {
      reconnaissance: "reconnaissance",
      credential_access: "credential access",
      lateral_movement: "lateral movement",
      execution: "execution"
    },
    sortField: { date: "date", title: "title", created_at: "created at", name: "name", status: "status" }
  },
  zh: {
    acgStatus: { ready: "就绪", draft: "草稿", disabled: "停用" },
    acgEnvironment: { production: "生产", staging: "预发", testing: "测试" },
    acgZone: { partner: "伙伴", internal: "内部", public_cloud: "公有云" },
    ddpRisk: { high: "高", medium: "中", low: "低" },
    ddpEventStatus: { open: "打开", investigating: "研判中", closed: "已关闭" },
    ddpIncidentStatus: { new: "新建", triaging: "分诊中", resolved: "已解决" },
    ddpVerdict: { unknown: "未知", malicious: "恶意", benign: "良性" },
    ddpAttackPhase: {
      reconnaissance: "侦察",
      credential_access: "凭证获取",
      lateral_movement: "横向移动",
      execution: "执行"
    },
    sortField: { date: "日期", title: "标题", created_at: "创建时间", name: "名称", status: "状态" }
  }
};

export function normalizeLocale(value: string | null | undefined): Locale {
  return value === "zh" ? "zh" : "en";
}

export function getTranslations(locale: Locale) {
  return translations[locale];
}

export function translateDomainValue(
  locale: Locale,
  group: keyof (typeof domainTranslations)["en"],
  value: string | undefined | null
) {
  if (!value) {
    return "";
  }
  return domainTranslations[locale][group][value] ?? value;
}
