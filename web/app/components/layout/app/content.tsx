import type { ReactNode } from "react";

export default function Content({ children }: { children: ReactNode }) {
  return <div className="content subtle-panel">{children}</div>;
}
