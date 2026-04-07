"use client";

import Topbar from "../shared/topbar";

type AppHeaderProps = {
  eyebrow: string;
  title: string;
};

export default function AppHeader({ eyebrow, title }: AppHeaderProps) {
  return <Topbar mode="app" eyebrow={eyebrow} title={title} />;
}
