import { redirect } from "next/navigation";
import { buildCapabilities, normalizeCapabilityId } from "../../components/services-workspace-config";
import { getCapabilityItems } from "../../components/services-workspace/types";

type ServicesCapabilityPageProps = {
  params: Promise<{
    capability: string;
  }>;
};

export default async function ServicesCapabilityPage({ params }: ServicesCapabilityPageProps) {
  const resolved = await params;
  const capabilityId = normalizeCapabilityId(resolved.capability);

  if (!capabilityId) {
    redirect("/services");
  }

  const capability = buildCapabilities("en").find(
    (item) => item.id === capabilityId
  );

  const firstSection = capability ? getCapabilityItems(capability)[0]?.id : null;

  if (!firstSection) {
    redirect("/services");
  }

  redirect(`/services/${capabilityId}/${firstSection}`);
}
