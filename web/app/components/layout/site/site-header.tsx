"use client";

import { useLocale } from "../../locale-provider";
import Topbar from "../shared/topbar";

export default function SiteHeader() {
  const { t } = useLocale();

  return <Topbar mode="site" eyebrow={t.nav.productSurface} title="IntuitionLab" />;
}
