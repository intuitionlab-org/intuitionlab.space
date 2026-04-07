"use client";

import { usePathname } from "next/navigation";
import { useLocale } from "../../locale-provider";

export default function SiteFooter() {
  const { t } = useLocale();
  const pathname = usePathname();

  if (pathname.startsWith("/services")) {
    return null;
  }

  return (
    <footer className="site-footer">
      <div className="site-footer__grid">
        <div>
          <p className="site-footer__eyebrow">{t.footer.formalStack}</p>
          <p className="site-footer__text">{t.footer.stackText}</p>
        </div>
        <div>
          <p className="site-footer__eyebrow">{t.footer.operatorHints}</p>
          <p className="site-footer__text">{t.footer.operatorHintsText}</p>
        </div>
        <div>
          <p className="site-footer__eyebrow">{t.footer.formalRoutes}</p>
          <p className="site-footer__text">{t.footer.routesText}</p>
        </div>
      </div>
    </footer>
  );
}
