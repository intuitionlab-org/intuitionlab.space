import Link from "next/link";
import { Badge } from "./ui/badge";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "./ui/card";

interface ServiceCardProps {
  name: string;
  status: string;
  detail: string;
  href?: string;
  metricLabel?: string;
  metricValue?: string;
  supportingLabel?: string;
  supportingValue?: string;
}

export default function ServiceCard({
  name,
  status,
  detail,
  href,
  metricLabel,
  metricValue,
  supportingLabel,
  supportingValue
}: ServiceCardProps) {
  const content = (
    <Card className="space-y-4">
      <CardHeader className="space-y-3">
        <div className="flex items-center justify-between gap-2">
          <CardTitle>{name}</CardTitle>
          <Badge variant="outline">{status}</Badge>
        </div>
        <CardDescription>{detail}</CardDescription>
      </CardHeader>
      {metricLabel && metricValue ? (
        <CardContent className="grid gap-3 sm:grid-cols-2">
          <div className="rounded-2xl border border-white/10 bg-white/5 px-4 py-3">
            <p className="text-[0.72rem] uppercase tracking-[0.14rem] text-text-muted">{metricLabel}</p>
            <p className="mt-2 text-2xl font-semibold text-text-primary">{metricValue}</p>
          </div>
          {supportingLabel && supportingValue ? (
            <div className="rounded-2xl border border-white/10 bg-white/5 px-4 py-3">
              <p className="text-[0.72rem] uppercase tracking-[0.14rem] text-text-muted">{supportingLabel}</p>
              <p className="mt-2 text-sm font-medium text-text-primary">{supportingValue}</p>
            </div>
          ) : null}
        </CardContent>
      ) : null}
    </Card>
  );

  if (!href) {
    return content;
  }

  return (
    <Link href={href} className="block transition-transform duration-150 hover:-translate-y-1">
      {content}
    </Link>
  );
}
