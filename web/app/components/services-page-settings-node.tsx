"use client";

import ServicesPageTemplate, {
  type ServicesFeedItem,
  type ServicesMetricItem
} from "./services-page-template";

type SettingsNodeProps = {
  locale: "en" | "zh";
  metrics: ServicesMetricItem[];
  feed: ServicesFeedItem[];
};

export default function ServicesPageSettingsNode({
  locale,
  metrics,
  feed
}: SettingsNodeProps) {
  return (
    <ServicesPageTemplate
      topGridClassName="grid gap-4 xl:grid-cols-[minmax(0,1.15fr)_minmax(0,0.95fr)]"
      leadEyebrow={locale === "zh" ? "节点设置工作面" : "Node settings workspace"}
      leadTitle={
        locale === "zh"
          ? "把节点运行形态、身份与激活边界放在同一个设置面"
          : "Keep runtime shape, node identity, and activation boundaries in one setting surface"
      }
      leadDescription={
        locale === "zh"
          ? "这里后续要承接真实节点配置，而不是只停留在静态说明。当前这一版先把页面骨架、说明层次和上下文区站稳。"
          : "This page will later host real node configuration. For now it should at least establish the layout skeleton, explanation hierarchy, and contextual support area."
      }
      asideEyebrow={locale === "zh" ? "配置原则" : "Configuration principles"}
      asidePoints={[
        locale === "zh" ? "先定义节点身份，再开放节点动作。" : "Define node identity before enabling node actions.",
        locale === "zh" ? "共享状态参数与节点局部参数分开。" : "Separate shared-state parameters from local node parameters.",
        locale === "zh" ? "任何激活动作都应可回看。" : "Any activation action should remain reviewable."
      ]}
      metrics={metrics}
      feedEyebrow={locale === "zh" ? "配置上下文" : "Configuration context"}
      feedItems={feed}
      feedGridClassName="mt-4 grid gap-3 xl:grid-cols-2"
    />
  );
}
