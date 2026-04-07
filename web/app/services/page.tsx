import type { Metadata } from "next";
import ServicesIndexContent from "../components/services-index-content";

export const metadata: Metadata = {
  title: "Services | IntuitionLab",
  description: "Enter the capability workspace for overview, policy, events, logs, knowledge, and settings."
};

export default async function ServicesPage() {
  return <ServicesIndexContent />;
}
