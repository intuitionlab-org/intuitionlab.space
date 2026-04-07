import { Badge } from "./ui/badge";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "./ui/card";

interface FeatureCardProps {
  title: string;
  detail: string;
  eyebrow?: string;
  accent?: string;
}

export default function FeatureCard({ title, detail, eyebrow, accent }: FeatureCardProps) {
  return (
    <Card
      className="space-y-0"
      style={{
        borderColor: accent ?? "rgba(255, 255, 255, 0.08)"
      }}
    >
      <CardHeader>
        {eyebrow ? <Badge variant="outline">{eyebrow}</Badge> : null}
        <CardTitle>{title}</CardTitle>
      </CardHeader>
      <CardContent>
        <CardDescription>{detail}</CardDescription>
      </CardContent>
    </Card>
  );
}
