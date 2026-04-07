import type { ReactNode } from "react";

export default function PageBody({ children }: { children: ReactNode }) {
  return <div className="page-body">{children}</div>;
}
