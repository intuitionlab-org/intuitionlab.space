"use client";

import { useLocale } from "./locale-provider";
import { Button } from "./ui/button";

export default function LocaleSwitcher() {
  const { locale, setLocale, t } = useLocale();

  return (
    <div className="flex items-center gap-2">
      <span className="text-xs uppercase tracking-[0.14rem] text-text-muted">{t.nav.language}</span>
      <div className="flex items-center gap-2">
        <Button
          size="sm"
          variant={locale === "en" ? "default" : "ghost"}
          onClick={() => setLocale("en")}
          type="button"
        >
          EN
        </Button>
        <Button
          size="sm"
          variant={locale === "zh" ? "default" : "ghost"}
          onClick={() => setLocale("zh")}
          type="button"
        >
          中文
        </Button>
      </div>
    </div>
  );
}
