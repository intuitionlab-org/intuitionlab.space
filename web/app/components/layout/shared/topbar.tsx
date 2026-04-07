"use client";

import Link from "next/link";
import clsx from "clsx";
import { usePathname } from "next/navigation";
import { Badge } from "../../ui/badge";
import { Button } from "../../ui/button";
import LocaleSwitcher from "../../locale-switcher";
import { useLocale } from "../../locale-provider";

type TopbarProps = {
  mode: "site" | "app";
  eyebrow: string;
  title: string;
};

export default function Topbar({ mode, eyebrow, title }: TopbarProps) {
  const pathname = usePathname();
  const { t } = useLocale();
  const navLinks = [
    { label: t.nav.home, href: "/" },
    { label: t.nav.services, href: "/services" },
    { label: t.nav.insights, href: "/insights" },
    { label: t.nav.concepts, href: "/concepts" },
    { label: t.nav.console, href: "/console" }
  ];

  if (mode === "app") {
    return (
      <header className="topbar topbar--app">
        <div className="topbar__brand topbar__brand--app">
          <div className="topbar__wordmark" aria-hidden="true">INTUITION LAB</div>
          <span className="sr-only">
            {title} · {eyebrow}
          </span>
        </div>

        <div className="topbar__actions topbar__actions--app">
          <div className="topbar__action-links">
            <Button asChild variant="outline" size="sm">
              <Link href="/">{t.nav.home}</Link>
            </Button>
            <Button asChild variant="subtle" size="sm">
              <Link href="/console">{t.nav.console}</Link>
            </Button>
          </div>
          <LocaleSwitcher />
        </div>
      </header>
    );
  }

  return (
    <header className="topbar topbar--site">
      <div className="topbar__brand">
        <div className="topbar__mark">IL</div>
        <div>
          <div className="topbar__eyebrow">{eyebrow}</div>
          <div className="topbar__title">{title}</div>
        </div>
      </div>

      <div className="topbar__actions">
        <LocaleSwitcher />
        <nav className="topbar__nav" aria-label="Primary">
          {navLinks.map((link) => (
            <Link
              key={link.href}
              href={link.href}
              className={clsx(
                "topbar__link",
                pathname === link.href || pathname.startsWith(`${link.href}/`)
                  ? "topbar__link--active"
                  : "topbar__link--idle"
              )}
            >
              {link.label}
            </Link>
          ))}
        </nav>
        <Badge className="tracking-[0.15rem]">IntuitionLab</Badge>
      </div>
    </header>
  );
}
