import Link from "next/link";

export interface FilterPillOption {
  active?: boolean;
  href: string;
  label: string;
}

interface FilterPillsProps {
  label: string;
  options: FilterPillOption[];
}

export default function FilterPills({ label, options }: FilterPillsProps) {
  return (
    <div className="space-y-2">
      <p className="text-[0.72rem] uppercase tracking-[0.16rem] text-text-muted">{label}</p>
      <div className="flex flex-wrap gap-2">
        {options.map((option) => (
          <Link
            key={`${label}-${option.label}`}
            href={option.href}
            className={`pill transition-colors duration-150 ${
              option.active
                ? "border-white/30 bg-white/12 text-text-primary"
                : "text-text-muted hover:border-white/20 hover:text-text-primary"
            }`}
          >
            {option.label}
          </Link>
        ))}
      </div>
    </div>
  );
}
