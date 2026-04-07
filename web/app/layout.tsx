import type { Metadata } from "next";
import { LocaleProvider } from "./components/locale-provider";
import { PlatformSummaryProvider } from "./components/platform-summary-provider";
import { getSiteUrl, siteConfig } from "../lib/site";
import "@xyflow/react/dist/style.css";
import "../styles/globals.css";

export const metadata: Metadata = {
  metadataBase: new URL(getSiteUrl()),
  title: {
    default: siteConfig.title,
    template: `%s | ${siteConfig.name}`
  },
  description: siteConfig.description,
  applicationName: siteConfig.name,
  openGraph: {
    type: "website",
    siteName: siteConfig.name,
    title: siteConfig.title,
    description: siteConfig.description,
    url: getSiteUrl()
  },
  twitter: {
    card: "summary_large_image",
    title: siteConfig.title,
    description: siteConfig.description
  }
};

export default function RootLayout({ children }: { children: React.ReactNode }) {
  return (
    <html lang="en">
      <body>
        <LocaleProvider>
          <PlatformSummaryProvider>{children}</PlatformSummaryProvider>
        </LocaleProvider>
      </body>
    </html>
  );
}
