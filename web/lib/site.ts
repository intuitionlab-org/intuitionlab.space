export const siteConfig = {
  name: "IntuitionLab",
  title: "IntuitionLab",
  description:
    "Application control gateway, deception defense, and operational insights on one formal product surface.",
  defaultUrl: "https://intuitionlab.local"
};

export function getSiteUrl() {
  return process.env.NEXT_PUBLIC_SITE_URL ?? siteConfig.defaultUrl;
}
