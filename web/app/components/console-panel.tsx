import Link from "next/link";
import { useLocale } from "./locale-provider";
import { Badge } from "./ui/badge";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "./ui/card";

interface ConsolePanelProps {
  title: string;
  summary: string;
  value: string;
  footer?: string;
  href?: string;
}

export default function ConsolePanel({ title, summary, value, footer, href }: ConsolePanelProps) {
  const { locale } = useLocale();
  const content = (
    <Card className="space-y-4">
      <CardHeader className="space-y-3">
        <CardTitle>{title}</CardTitle>
        <CardDescription>{summary}</CardDescription>
      </CardHeader>
      <CardContent>
        <p className="text-3xl font-semibold tracking-tight text-text-primary">{value}</p>
        <div className="mt-4 flex items-center justify-between gap-3">
          {footer ? <p className="text-xs uppercase tracking-[0.16rem] text-text-muted">{footer}</p> : <span />}
          {href ? <Badge variant="secondary">{locale === "zh" ? "查看" : "open view"}</Badge> : null}
        </div>
      </CardContent>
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
