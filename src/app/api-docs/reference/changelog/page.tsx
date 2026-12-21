export const metadata = { title: "Changelog — Inkoranyamuga API" };

const ENTRIES: { date: string; version: string; notes: string[] }[] = [
  {
    date: "2026-06-01",
    version: "v1.0.0",
    notes: [
      "Public launch of the Inkoranyamuga API.",
      "GET /api/terms with full-text search, domain & letter filters, pagination.",
      "GET /api/terms/:id for single-entry lookup.",
      "GET /api/domains lists every subject domain.",
      "Bearer-token authentication and 30 req/min rate limit.",
    ],
  },
  {
    date: "2026-05-15",
    version: "v0.9.0 (beta)",
    notes: [
      "Closed beta with research partners.",
      "Stabilized response shapes — no breaking changes since.",
    ],
  },
];

export default function ChangelogPage() {
  return (
    <div className="max-w-4xl px-5 sm:px-10 py-8 pb-24">
      <p
        className="text-[10px] uppercase tracking-[0.18em] mb-3"
        style={{ color: "var(--muted-soft)" }}
      >
        Getting Started
      </p>
      <h1
        className="font-display font-[700] leading-[1.05] tracking-tight mb-4"
        style={{
          fontSize: "clamp(1.8rem, 4.5vw, 2.6rem)",
          color: "var(--foreground)",
        }}
      >
        Changelog
      </h1>
      <p className="text-[14px] mb-10" style={{ color: "var(--muted)" }}>
        Notable changes to the Inkoranyamuga API. We follow semantic
        versioning and announce breaking changes at least 30 days in advance.
      </p>

      <div className="space-y-10">
        {ENTRIES.map((e) => (
          <article
            key={e.version}
            className="grid grid-cols-1 sm:grid-cols-[160px_1fr] gap-4"
          >
            <div>
              <p
                className="text-[11px] uppercase tracking-[0.14em]"
                style={{ color: "var(--muted-soft)" }}
              >
                {e.date}
              </p>
              <p
                className="text-[13px] font-semibold mt-1"
                style={{ color: "var(--accent-strong)" }}
              >
                {e.version}
              </p>
            </div>
            <ul
              className="space-y-2 text-[13.5px] leading-relaxed list-disc pl-5"
              style={{ color: "var(--muted)" }}
            >
              {e.notes.map((n) => (
                <li key={n}>{n}</li>
              ))}
            </ul>
          </article>
        ))}
      </div>
    </div>
  );
}
