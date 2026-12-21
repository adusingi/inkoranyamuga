import { notFound } from "next/navigation";
import Link from "next/link";
import postgres from "postgres";
import type { Metadata } from "next";

const client = postgres(
  process.env.DATABASE_URL ||
    "postgresql://postgres:postgres@localhost:5436/inkoranyamuga"
);

interface EntryRow {
  entry_id: string;
  headword_kin: string;
  pronunciation: string | null;
  synonym_kin: string | null;
  english_terms: string[];
  french_terms: string[];
  definition_kin: string;
  source_page: number | null;
  source_year: number | null;
  domain_name: string | null;
}

async function getEntry(id: string): Promise<EntryRow | null> {
  const rows = await client<EntryRow[]>`
    SELECT
      e.entry_id, e.headword_kin, e.pronunciation, e.synonym_kin,
      e.english_terms, e.french_terms, e.definition_kin,
      e.source_page, e.source_year, d.name AS domain_name
    FROM entries e
    LEFT JOIN domains d ON d.id = e.domain_id
    WHERE e.entry_id = ${id}
    LIMIT 1
  `;
  return rows[0] ?? null;
}

export async function generateMetadata({
  params,
}: {
  params: Promise<{ id: string }>;
}): Promise<Metadata> {
  const { id } = await params;
  const entry = await getEntry(id);
  if (!entry) return { title: "Not found" };
  return {
    title: `${entry.headword_kin} — Inkoranyamuga`,
    description: entry.definition_kin.slice(0, 160),
  };
}

export default async function EntryPage({
  params,
}: {
  params: Promise<{ id: string }>;
}) {
  const { id } = await params;
  const entry = await getEntry(id);
  if (!entry) notFound();

  return (
    <main className="max-w-3xl mx-auto w-full px-4 pt-8 pb-16">
      <Link
        href="/"
        className="inline-flex items-center gap-1.5 text-[11px] uppercase tracking-[0.14em] mb-6 transition-colors"
        style={{ color: "var(--muted-soft)" }}
      >
        <svg width="12" height="12" fill="none" stroke="currentColor" viewBox="0 0 24 24">
          <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M15 19l-7-7 7-7" />
        </svg>
        Back
      </Link>

      <div
        className="rounded-2xl p-6 sm:p-8"
        style={{ background: "var(--panel)", border: "1px solid var(--line)" }}
      >

      <h1
        className="font-display font-[700] leading-[0.9] tracking-tight mb-2"
        style={{ fontSize: "clamp(2rem, 6vw, 3rem)", color: "var(--foreground)" }}
      >
        {entry.headword_kin}
      </h1>

      {entry.pronunciation && (
        <p className="text-[13px] font-mono mb-6" style={{ color: "var(--muted)" }}>
          {entry.pronunciation}
        </p>
      )}

      <div className="mb-6" style={{ borderTop: "1px solid var(--line)" }} />

      <p className="text-[14px] leading-relaxed mb-8" style={{ color: "var(--muted)" }}>
        {entry.definition_kin}
      </p>

      <dl className="space-y-3">
        {entry.english_terms.length > 0 && (
          <div className="flex gap-5">
            <dt className="text-[11px] uppercase tracking-[0.14em] w-20 flex-shrink-0 pt-px" style={{ color: "var(--muted-soft)" }}>
              English
            </dt>
            <dd className="text-[13px]" style={{ color: "var(--foreground)" }}>
              {entry.english_terms.join(" · ")}
            </dd>
          </div>
        )}

        {entry.french_terms.length > 0 && (
          <div className="flex gap-5">
            <dt className="text-[11px] uppercase tracking-[0.14em] w-20 flex-shrink-0 pt-px" style={{ color: "var(--muted-soft)" }}>
              Français
            </dt>
            <dd className="text-[13px]" style={{ color: "var(--foreground)" }}>
              {entry.french_terms.join(" · ")}
            </dd>
          </div>
        )}

        {entry.synonym_kin && (
          <div className="flex gap-5">
            <dt className="text-[11px] uppercase tracking-[0.14em] w-20 flex-shrink-0 pt-px" style={{ color: "var(--muted-soft)" }}>
              Synonym
            </dt>
            <dd className="text-[13px]" style={{ color: "var(--foreground)" }}>
              {entry.synonym_kin}
            </dd>
          </div>
        )}

        {entry.domain_name && (
          <div className="flex gap-5">
            <dt className="text-[11px] uppercase tracking-[0.14em] w-20 flex-shrink-0 pt-px" style={{ color: "var(--muted-soft)" }}>
              Domain
            </dt>
            <dd>
              <span
                className="inline-flex items-center text-[11px] px-[6px] py-[2px] rounded-[3px]"
                style={{
                  border: "1px solid color-mix(in srgb, var(--line) 88%, transparent)",
                  background: "var(--chip-background)",
                  color: "var(--chip-foreground)",
                }}
              >
                {entry.domain_name}
              </span>
            </dd>
          </div>
        )}

        {entry.source_page && (
          <div className="flex gap-5">
            <dt className="text-[11px] uppercase tracking-[0.14em] w-20 flex-shrink-0 pt-px" style={{ color: "var(--muted-soft)" }}>
              Source
            </dt>
            <dd className="text-[12px]" style={{ color: "var(--muted-soft)" }}>
              <a
                href="https://www.rwandaheritage.gov.rw/fileadmin/user_upload/RCHA/Publications/Published_Books/Inkoranyamuga_y_ikoranabuhanga.pdf"
                target="_blank"
                rel="noopener noreferrer"
                className="hover:underline"
                style={{ color: "var(--accent)" }}
              >
                Inkoranyamuga y&apos;ikoranabuhanga
              </a>
              {", p."}{entry.source_page}
              {entry.source_year && ` (${entry.source_year})`}
            </dd>
          </div>
        )}
      </dl>
      </div>
    </main>
  );
}
