import type { Locale } from "@lib/i18n";
import type { ServicesPageType, ServicesWorkSurfaceType } from "./services-workspace/types";

type ServicesPageTemplateCopy = {
  asideEyebrow: string;
  feedEyebrow: string;
  feedHelperText?: string;
};

export function getServicesPageTemplateCopy(
  locale: Locale,
  pageType: ServicesPageType,
  workSurfaceType: ServicesWorkSurfaceType
): ServicesPageTemplateCopy {
  if (workSurfaceType === "list") {
    return locale === "zh"
      ? {
          asideEyebrow: "记录重点",
          feedEyebrow: "相关记录"
        }
      : {
          asideEyebrow: "Record focus",
          feedEyebrow: "Related records"
        };
  }

  if (workSurfaceType === "queue") {
    return locale === "zh"
      ? {
          asideEyebrow: "队列重点",
          feedEyebrow: "队列上下文"
        }
      : {
          asideEyebrow: "Queue focus",
          feedEyebrow: "Queue context"
        };
  }

  if (workSurfaceType === "history") {
    return locale === "zh"
      ? {
          asideEyebrow: "历史重点",
          feedEyebrow: "历史轨迹"
        }
      : {
          asideEyebrow: "History focus",
          feedEyebrow: "History trail"
        };
  }

  if (workSurfaceType === "workflow") {
    return locale === "zh"
      ? {
          asideEyebrow: "决策点",
          feedEyebrow: "最近流程"
        }
      : {
          asideEyebrow: "Decision points",
          feedEyebrow: "Recent workflow"
        };
  }

  if (workSurfaceType === "detail") {
    return locale === "zh"
      ? {
          asideEyebrow: "详情重点",
          feedEyebrow: "相关上下文"
        }
      : {
          asideEyebrow: "Detail focus",
          feedEyebrow: "Related context"
        };
  }

  if (workSurfaceType === "reference") {
    return locale === "zh"
      ? {
          asideEyebrow: "说明职责",
          feedEyebrow: "相关知识"
        }
      : {
          asideEyebrow: "Reference focus",
          feedEyebrow: "Related knowledge"
        };
  }

  if (workSurfaceType === "form") {
    return locale === "zh"
      ? {
          asideEyebrow: "配置重点",
          feedEyebrow: "配置上下文"
        }
      : {
          asideEyebrow: "Configuration focus",
          feedEyebrow: "Configuration context"
        };
  }

  if (pageType === "overview") {
    return locale === "zh"
      ? {
          asideEyebrow: "当前判断",
          feedEyebrow: "最近变化",
          feedHelperText: "在进入更深工作区前，先统一扫过这批最近项。"
        }
      : {
          asideEyebrow: "Current judgment",
          feedEyebrow: "Recent changes",
          feedHelperText: "Scan these items before moving into deeper workspaces."
        };
  }

  return locale === "zh"
    ? {
        asideEyebrow: "操作重点",
        feedEyebrow: "相关上下文"
      }
    : {
        asideEyebrow: "Operator focus",
        feedEyebrow: "Context feed"
      };
}
