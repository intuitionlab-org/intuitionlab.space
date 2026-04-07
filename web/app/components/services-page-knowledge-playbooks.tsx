"use client";

import ServicesPageTemplate, {
  type ServicesFeedItem,
  type ServicesMetricItem
} from "./services-page-template";
import { getPlaybookSamples } from "./services-page-samples";
import WorkSurfaceReference from "./work-surfaces/work-surface-reference";

type KnowledgePlaybooksProps = {
  locale: "en" | "zh";
  metrics: ServicesMetricItem[];
  feed: ServicesFeedItem[];
};

export default function ServicesPageKnowledgePlaybooks({
  locale,
  metrics,
  feed
}: KnowledgePlaybooksProps) {
  const entries = getPlaybookSamples(locale);

  return (
    <div className="space-y-5">
      <ServicesPageTemplate
        topGridClassName="grid gap-4 xl:grid-cols-[minmax(0,1.15fr)_minmax(0,0.95fr)]"
        leadEyebrow={locale === "zh" ? "手册工作面" : "Playbook workspace"}
        leadTitle={
          locale === "zh"
            ? "把推荐处理路径沉淀成可复用手册"
            : "Capture recommended handling paths as reusable playbooks"
        }
        leadDescription={
          locale === "zh"
            ? "手册页不承担实时判断，它负责把已经稳定的处理方法以可复用方式保存下来。"
            : "The playbook surface does not own live judgment. It preserves stable handling patterns in reusable form."
        }
        asideEyebrow={locale === "zh" ? "参考重点" : "Reference focus"}
        asidePoints={[
          locale === "zh" ? "手册页负责推荐路径，不负责当前实时态势。" : "A playbook recommends paths; it does not represent live state.",
          locale === "zh" ? "每个手册都应明确输入、动作与预期结果。" : "Every playbook should clarify input, actions, and expected outcomes.",
          locale === "zh" ? "可复用认知要和真实工作面建立回链。" : "Reusable knowledge should link back to live work surfaces."
        ]}
        metrics={metrics}
        feedEyebrow={locale === "zh" ? "相关知识" : "Related knowledge"}
        feedItems={feed}
        feedGridClassName="mt-4 grid gap-3 xl:grid-cols-2"
      />

      <WorkSurfaceReference
        eyebrow={locale === "zh" ? "操作手册" : "Playbooks"}
        title={locale === "zh" ? "Playbooks" : "Playbooks"}
        description={
          locale === "zh"
            ? "这里后续应承接手册目录、步骤、输入条件和关联工作面。"
            : "This surface should later host the playbook catalog, ordered steps, prerequisites, and linked work surfaces."
        }
        entries={entries}
      />
    </div>
  );
}
