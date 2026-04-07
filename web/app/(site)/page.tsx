import type { Metadata } from "next";
import HomeRuntimeContent from "../components/home-runtime-content";
import RuntimeBanner from "../components/runtime-banner";

export const metadata: Metadata = {
  title: "IntuitionLab",
  description:
    "Application control gateway, deception defense, and operational insights on one formal product surface."
};

export default async function HomePage() {
  return (
    <>
      <RuntimeBanner />
      <HomeRuntimeContent />
    </>
  );
}
