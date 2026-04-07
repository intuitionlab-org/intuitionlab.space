"use client";

import { useState } from "react";
import { Button } from "./ui/button";
import { Input } from "./ui/input";
import { getRuntimeParameterSamples } from "./services-page-samples";
import ServicesPageTemplate, {
  type ServicesFeedItem,
  type ServicesMetricItem
} from "./services-page-template";
import WorkSurfaceForm from "./work-surfaces/work-surface-form";

type SettingsRuntimeParametersProps = {
  locale: "en" | "zh";
  metrics: ServicesMetricItem[];
  feed: ServicesFeedItem[];
};

export default function ServicesPageSettingsRuntimeParameters({
  locale,
  metrics,
  feed
}: SettingsRuntimeParametersProps) {
  const [sharedRefreshWindow, setSharedRefreshWindow] = useState("30s");
  const [publishTimeout, setPublishTimeout] = useState("120s");
  const [localQueueLimit, setLocalQueueLimit] = useState("200");
  const [fallbackMode, setFallbackMode] = useState("observe");
  const [dirty, setDirty] = useState(false);
  const sampleGroups = getRuntimeParameterSamples(locale);

  const groups =
    locale === "zh"
      ? [
          {
            title: sampleGroups[0].title,
            description: sampleGroups[0].description,
            fields: [
              {
                label: sampleGroups[0].fields[0].label,
                control: (
                  <Input
                    value={sharedRefreshWindow}
                    onChange={(event) => {
                      setSharedRefreshWindow(event.target.value);
                      setDirty(true);
                    }}
                  />
                ),
                hint: sampleGroups[0].fields[0].hint
              },
              {
                label: sampleGroups[0].fields[1].label,
                control: (
                  <Input
                    value={publishTimeout}
                    onChange={(event) => {
                      setPublishTimeout(event.target.value);
                      setDirty(true);
                    }}
                  />
                ),
                hint: sampleGroups[0].fields[1].hint
              }
            ]
          },
          {
            title: sampleGroups[1].title,
            description: sampleGroups[1].description,
            fields: [
              {
                label: sampleGroups[1].fields[0].label,
                control: (
                  <Input
                    value={localQueueLimit}
                    onChange={(event) => {
                      setLocalQueueLimit(event.target.value);
                      setDirty(true);
                    }}
                  />
                ),
                hint: sampleGroups[1].fields[0].hint
              },
              {
                label: sampleGroups[1].fields[1].label,
                control: (
                  <Input
                    value={fallbackMode}
                    onChange={(event) => {
                      setFallbackMode(event.target.value);
                      setDirty(true);
                    }}
                  />
                ),
                hint: sampleGroups[1].fields[1].hint
              }
            ]
          }
        ]
      : [
          {
            title: sampleGroups[0].title,
            description: sampleGroups[0].description,
            fields: [
              {
                label: sampleGroups[0].fields[0].label,
                control: (
                  <Input
                    value={sharedRefreshWindow}
                    onChange={(event) => {
                      setSharedRefreshWindow(event.target.value);
                      setDirty(true);
                    }}
                  />
                ),
                hint: sampleGroups[0].fields[0].hint
              },
              {
                label: sampleGroups[0].fields[1].label,
                control: (
                  <Input
                    value={publishTimeout}
                    onChange={(event) => {
                      setPublishTimeout(event.target.value);
                      setDirty(true);
                    }}
                  />
                ),
                hint: sampleGroups[0].fields[1].hint
              }
            ]
          },
          {
            title: sampleGroups[1].title,
            description: sampleGroups[1].description,
            fields: [
              {
                label: sampleGroups[1].fields[0].label,
                control: (
                  <Input
                    value={localQueueLimit}
                    onChange={(event) => {
                      setLocalQueueLimit(event.target.value);
                      setDirty(true);
                    }}
                  />
                ),
                hint: sampleGroups[1].fields[0].hint
              },
              {
                label: sampleGroups[1].fields[1].label,
                control: (
                  <Input
                    value={fallbackMode}
                    onChange={(event) => {
                      setFallbackMode(event.target.value);
                      setDirty(true);
                    }}
                  />
                ),
                hint: sampleGroups[1].fields[1].hint
              }
            ]
          }
        ];

  return (
    <ServicesPageTemplate
      topGridClassName="grid gap-4 xl:grid-cols-[minmax(0,1.15fr)_minmax(0,0.95fr)]"
      leadEyebrow={locale === "zh" ? "运行参数工作面" : "Runtime parameter workspace"}
      leadTitle={
        locale === "zh"
          ? "把共享默认值、本地覆盖和校验点收进同一个配置面"
          : "Keep shared defaults, local overrides, and validation points on one configuration surface"
      }
      leadDescription={
        locale === "zh"
          ? "这里后续应成为真实配置页：支持调整参数、校验影响、保存变更并查看是否已经传播。"
          : "This page should become the real configuration surface for adjusting parameters, validating impact, saving changes, and checking propagation state."
      }
      asideEyebrow={locale === "zh" ? "配置重点" : "Configuration focus"}
      asidePoints={[
        locale === "zh" ? "共享默认值和本地覆盖必须分开。" : "Shared defaults and local overrides must stay separate.",
        locale === "zh" ? "任何改动都应在保存前给出影响提示。" : "Every change should expose impact before save.",
        locale === "zh" ? "配置页应可追溯最近一次变更。" : "The configuration view should remain traceable to the latest change."
      ]}
      metrics={metrics}
      feedEyebrow={locale === "zh" ? "配置上下文" : "Configuration context"}
      feedItems={feed}
      feedGridClassName="mt-4 grid gap-3 xl:grid-cols-2"
      mainSurface={
        <WorkSurfaceForm
          eyebrow={locale === "zh" ? "参数表单" : "Parameter form"}
          title={locale === "zh" ? "Runtime parameters" : "Runtime parameters"}
          description={
            locale === "zh"
              ? "这里后续应承接真实参数表单、校验提示和保存动作。"
              : "This surface should later host the real parameter form, validation hints, and save action."
          }
          groups={groups}
          actions={
            <>
              <Button
                type="button"
                variant="outline"
                onClick={() => {
                  setSharedRefreshWindow("30s");
                  setPublishTimeout("120s");
                  setLocalQueueLimit("200");
                  setFallbackMode("observe");
                  setDirty(false);
                }}
              >
                {locale === "zh" ? "重置" : "Reset"}
              </Button>
              <Button type="button" disabled={!dirty}>
                {locale === "zh" ? "保存变更" : "Save changes"}
              </Button>
            </>
          }
        />
      }
    />
  );
}
