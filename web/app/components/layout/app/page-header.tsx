import type { ReactNode } from "react";

export default function PageHeader({ children }: { children: ReactNode }) {
  return <div className="page-header">{children}</div>;
}
