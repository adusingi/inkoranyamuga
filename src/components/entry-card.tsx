import Link from "next/link";
import type { SearchEntry } from "@/lib/search";

interface EntryCardProps {
  entry: SearchEntry;
}

export function EntryCard({ entry }: EntryCardProps) {
  return (
    <div className="py-[10px] min-w-0">
      <Link
        href={`/entry/${entry.entry_id}`}
        className="font-display text-[18px] leading-[1.25] no-underline hover:underline block mb-1"
        style={{ color: "var(--foreground)" }}
        onMouseEnter={(e) =>
          ((e.currentTarget as HTMLElement).style.color = "var(--accent-strong)")
        }
        onMouseLeave={(e) =>
          ((e.currentTarget as HTMLElement).style.color = "var(--foreground)")
        }
      >
        {entry.headword_kin}
      </Link>
      <div className="flex items-center flex-wrap gap-2">
        {entry.english_terms.length > 0 && (
          <span className="text-[15px]" style={{ color: "var(--muted-soft)" }}>
            {entry.english_terms.slice(0, 3).join(" · ")}
            {entry.english_terms.length > 3 && " …"}
          </span>
        )}
        {entry.domain_name && (
          <span
            className="inline-flex items-center text-[11px] px-[6px] py-[2px] rounded-[3px]"
            style={{
              border: "1px solid color-mix(in srgb, var(--line) 88%, transparent)",
              background: "var(--chip-background)",
              color: "var(--chip-foreground)",
            }}
          >
            {entry.domain_name.length > 30
              ? entry.domain_name.slice(0, 28) + "…"
              : entry.domain_name}
          </span>
        )}
      </div>
      {/* Separator line after each card except last */}
      <div
        className="mt-[10px] w-6 h-px"
        style={{ background: "var(--line)" }}
      />
    </div>
  );
}
