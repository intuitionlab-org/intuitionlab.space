import type { Metadata } from "next";
import ConsoleRuntimeContent from "../../components/console-runtime-content";
import RuntimeBanner from "../../components/runtime-banner";

export const metadata: Metadata = {
  title: "Console | IntuitionLab",
  description: "Lightweight operational console backed by the formal shared API."
};

export default async function ConsolePage() {
  return (
    <>
      <RuntimeBanner />
      <ConsoleRuntimeContent />
    </>
  );
}
