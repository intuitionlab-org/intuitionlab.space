"use client";

import Link from "next/link";
import { useLocale } from "./locale-provider";

interface CollectionPagerProps {
  currentPage: number;
  nextHref?: string;
  previousHref?: string;
  totalItems: number;
  totalPages: number;
}

function PagerLink({
  href,
  label
}: {
  href?: string;
  label: string;
}) {
  if (!href) {
    return <span className="pill opacity-50">{label}</span>;
  }

  return (
    <Link href={href} className="pill transition-colors duration-150 hover:border-white/20 hover:text-text-primary">
      {label}
    </Link>
  );
}

export default function CollectionPager({
  currentPage,
  nextHref,
  previousHref,
  totalItems,
  totalPages
}: CollectionPagerProps) {
  const { t } = useLocale();

  return (
    <div className="flex flex-wrap items-center justify-between gap-3 rounded-[1.25rem] border border-white/10 bg-white/5 px-5 py-4">
      <div>
        <p className="text-[0.72rem] uppercase tracking-[0.16rem] text-text-muted">{t.common.pageState}</p>
        <p className="mt-2 text-sm text-text-primary">{t.common.pageStatus(currentPage, totalPages, totalItems)}</p>
      </div>
      <div className="flex flex-wrap gap-2">
        <PagerLink href={previousHref} label={t.common.previous} />
        <PagerLink href={nextHref} label={t.common.next} />
      </div>
    </div>
  );
}
