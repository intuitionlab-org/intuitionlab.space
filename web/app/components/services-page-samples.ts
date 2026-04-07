import type { Locale } from "@lib/i18n";

export function getExposurePolicySamples(locale: Locale) {
  return locale === "zh"
    ? [
        { id: "exposure-core", name: "默认暴露控制", note: "核心可达面约束集", scope: "公网入口", mode: "live", modeLabel: "强制", lastPublish: "10 分钟前", hits: 128 },
        { id: "exposure-watch", name: "观察模式策略", note: "用于灰度验证命中面", scope: "共享数据空间", mode: "observe", modeLabel: "观察", lastPublish: "42 分钟前", hits: 39 },
        { id: "exposure-temporary", name: "临时豁免", note: "限时例外范围", scope: "路径节点 A", mode: "live", modeLabel: "例外", lastPublish: "2 小时前", hits: 4 }
      ]
    : [
        { id: "exposure-core", name: "Default exposure control", note: "Core externally reachable surface set", scope: "Internet edge", mode: "live", modeLabel: "Enforced", lastPublish: "10 min ago", hits: 128 },
        { id: "exposure-watch", name: "Observation mode policy", note: "Used to validate the hit surface before promotion", scope: "Shared data space", mode: "observe", modeLabel: "Observe", lastPublish: "42 min ago", hits: 39 },
        { id: "exposure-temporary", name: "Temporary exception", note: "Time-boxed exception scope", scope: "Path node A", mode: "live", modeLabel: "Exception", lastPublish: "2 hours ago", hits: 4 }
      ];
}

export function getPriorityQueueSamples(locale: Locale) {
  return locale === "zh"
    ? [
        { id: "evt-1042", title: "共享状态外发命中升高", detail: "路径节点 A 在 5 分钟内出现持续命中，需要确认是否进入策略调整。", priority: "P1", owner: "值班分析员", nextStep: "进入分诊" },
        { id: "evt-1037", title: "同源多次访问异常聚集", detail: "单一来源在多个策略对象上持续尝试，需要确认是否进入关联分析。", priority: "P2", owner: "策略值守", nextStep: "进入关联" },
        { id: "evt-1031", title: "回滚后事件仍持续", detail: "最新回滚动作后仍有相同事件进入，应检查是否遗漏命中面。", priority: "P2", owner: "平台负责人", nextStep: "查看时间线" }
      ]
    : [
        { id: "evt-1042", title: "Shared-state egress hits are rising", detail: "Path node A shows sustained hits over the last five minutes and may require a policy adjustment.", priority: "P1", owner: "Duty analyst", nextStep: "Move to triage" },
        { id: "evt-1037", title: "Repeated access anomalies from one source", detail: "The same source keeps touching multiple policy objects and may need correlation review.", priority: "P2", owner: "Policy operator", nextStep: "Open correlation" },
        { id: "evt-1031", title: "Events continue after rollback", detail: "The same event remains active after the latest rollback and may indicate a missed hit surface.", priority: "P2", owner: "Platform lead", nextStep: "Review timeline" }
      ];
}

export function getPublishHistorySamples(locale: Locale) {
  return locale === "zh"
    ? [
        { id: "pub-410", title: "发布 exposure-core@v18", detail: "默认暴露控制从观察转为强制，并同步到路径节点 A / B。", meta: "10 分钟前" },
        { id: "pub-409", title: "发布 access-edge@v11", detail: "更新入口处理路径，新增人工复核前置条件。", meta: "今天 09:40" },
        { id: "pub-408", title: "发布 response-signal@v7", detail: "更新命中后动作阈值，并保持共享状态传播窗口。", meta: "昨天 18:12" }
      ]
    : [
        { id: "pub-410", title: "Published exposure-core@v18", detail: "The default exposure control moved from observe to enforce and was propagated to path nodes A / B.", meta: "10 min ago" },
        { id: "pub-409", title: "Published access-edge@v11", detail: "The entry path treatment was updated and now requires operator review before promotion.", meta: "Today 09:40" },
        { id: "pub-408", title: "Published response-signal@v7", detail: "The hit-action threshold changed while the shared-state propagation window remained stable.", meta: "Yesterday 18:12" }
      ];
}

export function getRuntimeParameterSamples(locale: Locale) {
  return locale === "zh"
    ? [
        {
          title: "共享运行参数",
          description: "这些值会影响所有接入同一共享状态的节点。",
          fields: [
            { key: "sharedRefreshWindow", label: "Shared refresh window", initialValue: "30s", hint: "共享状态刷新窗口" },
            { key: "publishTimeout", label: "Policy publish timeout", initialValue: "120s", hint: "策略发布超时" }
          ]
        },
        {
          title: "节点本地覆盖",
          description: "仅在当前节点生效，用于灰度或例外运行。",
          fields: [
            { key: "localQueueLimit", label: "Local queue limit", initialValue: "200", hint: "本地队列上限" },
            { key: "fallbackMode", label: "Fallback mode", initialValue: "observe", hint: "异常时回退模式" }
          ]
        }
      ]
    : [
        {
          title: "Shared runtime parameters",
          description: "These values affect every node attached to the same shared state.",
          fields: [
            { key: "sharedRefreshWindow", label: "Shared refresh window", initialValue: "30s", hint: "How often the shared state refreshes." },
            { key: "publishTimeout", label: "Policy publish timeout", initialValue: "120s", hint: "Maximum publish propagation window." }
          ]
        },
        {
          title: "Local overrides",
          description: "These values apply only on the current node for canary or exception handling.",
          fields: [
            { key: "localQueueLimit", label: "Local queue limit", initialValue: "200", hint: "Maximum local queue depth." },
            { key: "fallbackMode", label: "Fallback mode", initialValue: "observe", hint: "Fallback mode when propagation fails." }
          ]
        }
      ];
}

export function getEffectiveStateSamples(locale: Locale) {
  return locale === "zh"
    ? [
        { label: "Live version", value: "v18", note: "当前全局共享状态中正在生效的暴露控制版本。" },
        { label: "Propagation", value: "2 / 2 nodes", note: "路径节点 A / B 已确认接收并应用。" },
        { label: "Fallback", value: "observe path retained", note: "例外模式仍保留观察回退路径。" }
      ]
    : [
        { label: "Live version", value: "v18", note: "The exposure control version currently in force across shared state." },
        { label: "Propagation", value: "2 / 2 nodes", note: "Path nodes A / B confirmed receipt and application." },
        { label: "Fallback", value: "observe path retained", note: "The exception path still keeps an observe fallback." }
      ];
}

export function getPlaybookSamples(locale: Locale) {
  return locale === "zh"
    ? [
        { title: "暴露收缩手册", detail: "当共享状态命中升高时，先看策略列表，再看发布历史，最后决定是否回滚。", signal: "policy" },
        { title: "优先队列处理手册", detail: "当多个事件同时进入时，先按优先级认领，再决定是否进入分诊。", signal: "queue" },
        { title: "运行参数变更手册", detail: "先修改共享默认值，再验证节点本地覆盖，最后保存并观察传播。", signal: "runtime" }
      ]
    : [
        { title: "Exposure contraction playbook", detail: "When shared-state hits rise, inspect the policy list first, then publish history, and only then decide whether to roll back.", signal: "policy" },
        { title: "Priority queue handling playbook", detail: "When multiple events arrive together, assign in priority order first, then decide whether to move into triage.", signal: "queue" },
        { title: "Runtime parameter change playbook", detail: "Adjust shared defaults first, validate local overrides next, then save and watch propagation.", signal: "runtime" }
      ];
}
