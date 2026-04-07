/** @type {import('next').NextConfig} */
const isDesktopBuild = process.env.NEXT_OUTPUT_MODE === "export";

const nextConfig = {
  reactStrictMode: true,
  output: isDesktopBuild ? "export" : undefined,
  images: {
    unoptimized: isDesktopBuild
  }
};

module.exports = nextConfig;
