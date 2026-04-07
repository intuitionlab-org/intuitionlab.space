"use client";

import SiteHeader from "./site-header";
import SiteFooter from "./site-footer";

export default function SiteShell({ children }: { children: React.ReactNode }) {
  return (
    <div className="site-shell">
      <div className="site-container">
        <SiteHeader />
        {children}
        <SiteFooter />
      </div>
    </div>
  );
}
