import type { Metadata } from "next";
import Link from "next/link";

export const metadata: Metadata = {
  title: "About — Inkoranyamuga",
  description:
    "About the Inkoranyamuga online dictionary — data source, methodology, and attribution.",
};

export default function AboutPage() {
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

      <h1
        className="font-display font-[700] leading-[0.9] tracking-tight mb-6"
        style={{ fontSize: "clamp(2rem, 6vw, 3rem)", color: "var(--foreground)" }}
      >
        About
      </h1>

      <div
        className="rounded-2xl p-6 sm:p-8"
        style={{ background: "var(--panel)", border: "1px solid var(--line)" }}
      >
      <div className="space-y-8 text-[13px] leading-relaxed" style={{ color: "var(--muted)" }}>
        <section>
          <h2
            className="text-[11px] uppercase tracking-[0.18em] mb-3"
            style={{ color: "var(--muted-soft)" }}
          >
            Data source
          </h2>
          <p>
            This dictionary contains 1,356 Kinyarwanda IT terms published by the{" "}
            <a
              href="https://www.rwandaheritage.gov.rw/"
              target="_blank"
              rel="noopener noreferrer"
              className="hover:underline"
              style={{ color: "var(--accent)" }}
            >
              Rwanda Cultural Heritage Academy (RCHA)
            </a>{" "}
            in the publication{" "}
            <a
              href="https://www.rwandaheritage.gov.rw/fileadmin/user_upload/RCHA/Publications/Published_Books/Inkoranyamuga_y_ikoranabuhanga.pdf"
              target="_blank"
              rel="noopener noreferrer"
              className="hover:underline"
              style={{ color: "var(--accent)" }}
            >
              <em>Inkoranyamuga y&apos;ikoranabuhanga</em>
            </a>{" "}
            (published Apr 22, 2026). All intellectual property rights in the
            data belong to RCHA.
          </p>
          <p className="mt-3">
            Inkoranyamuga is an independent project. It is not affiliated with,
            endorsed by, or maintained by RCHA.
          </p>
        </section>

        <section>
          <h2
            className="text-[11px] uppercase tracking-[0.18em] mb-3"
            style={{ color: "var(--muted-soft)" }}
          >
            Data quality
          </h2>
          <p>
            Entries were extracted automatically from the RCHA PDF and have not
            been manually verified. Some entries may contain parsing artefacts.
            If you find an error, please use the{" "}
            <Link
              href="/contact"
              className="hover:underline"
              style={{ color: "var(--accent)" }}
            >
              contact form
            </Link>{" "}
            to report it.
          </p>
        </section>

        <section>
          <h2
            className="text-[11px] uppercase tracking-[0.18em] mb-3"
            style={{ color: "var(--muted-soft)" }}
          >
            REST API
          </h2>
          <p className="mb-3">
            This site exposes a public REST API for programmatic access:
          </p>
          <pre
            className="text-[12px] p-4 overflow-x-auto leading-relaxed"
            style={{
              background: "var(--panel)",
              border: "1px solid var(--line)",
              color: "var(--muted)",
            }}
          >
{`GET /api/terms?q=database&page=1&limit=20
GET /api/terms?letter=A
GET /api/terms/rcha-it-000001
GET /api/domains`}
          </pre>
          <p className="mt-3">
            All endpoints return JSON and require an API key — see the{" "}
            <Link href="/api-docs" className="hover:underline" style={{ color: "var(--accent)" }}>
              API documentation
            </Link>{" "}
            for full reference and a free key.
          </p>
        </section>

        <section>
          <h2
            className="text-[11px] uppercase tracking-[0.18em] mb-3"
            style={{ color: "var(--muted-soft)" }}
          >
            Credits
          </h2>
          <p>
            Data published by{" "}
            <a
              href="https://www.rwandaheritage.gov.rw/"
              target="_blank"
              rel="noopener noreferrer"
              className="hover:underline"
              style={{ color: "var(--accent)" }}
            >
              Rwanda Cultural Heritage Academy
            </a>{" "}
            (2026). This online interface was built by{" "}
            <a
              href="https://academy.mobayilo.com"
              target="_blank"
              rel="noopener noreferrer"
              className="hover:underline"
              style={{ color: "var(--accent)" }}
            >
              Mobayilo Academy
            </a>
            .
          </p>
        </section>
      </div>
      </div>
    </main>
  );
}
