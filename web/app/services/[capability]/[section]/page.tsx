import ServicesSectionContent from "../../../components/services-section-content";
import type { Metadata } from "next";
import { buildCapabilities, normalizeCapabilityId } from "../../../components/services-workspace-config";
import { getCapabilityItems } from "../../../components/services-workspace/types";

type ServicesSectionPageProps = {
  params: Promise<{
    capability: string;
    section: string;
  }>;
};

export async function generateMetadata({
  params
}: ServicesSectionPageProps): Promise<Metadata> {
  const resolved = await params;
  const capabilityId = normalizeCapabilityId(resolved.capability);

  if (!capabilityId) {
    return {
      title: "Services | IntuitionLab"
    };
  }

  const capability = buildCapabilities("en").find((item) => item.id === capabilityId);
  const section = capability ? getCapabilityItems(capability).find((item) => item.id === resolved.section) : null;

  return {
    title: section && capability ? `${section.title} | ${capability.label}` : "Services | IntuitionLab",
    description: section?.summary ?? capability?.description ?? "Capability workspace page."
  };
}

export default async function ServicesSectionPage() {
  return <ServicesSectionContent />;
}
