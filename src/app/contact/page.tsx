import type { Metadata } from "next";
import Link from "next/link";
import { ContactForm } from "./ContactForm";

export const metadata: Metadata = {
  title: "Contact — Inkoranyamuga",
  description:
    "Submit a correction or new term suggestion for the Inkoranyamuga Kinyarwanda IT dictionary.",
};

export default async function ContactPage({
  searchParams,
}: {
  searchParams: Promise<{ mode?: string }>;
}) {
  const { mode } = await searchParams;
  const isApiKeyRotation = mode === "api-key-rotation";

  return (
    <div className="flex w-full">

      {/* ── Sidebar ────────────────────────────────────────────────────── */}
      <aside
        className="hidden lg:block w-56 flex-shrink-0"
        style={{ borderRight: "1px solid var(--line)" }}
      >
        <div
          className="sticky top-14 overflow-y-auto"
          style={{ height: "calc(100vh - 56px)" }}
        >
          <nav className="p-5 space-y-6">

            <div>
              <p className="text-[10px] uppercase tracking-[0.18em] mb-3" style={{ color: "var(--muted-soft)" }}>
                Navigation
              </p>
              <ul className="space-y-1">
                <li><Link href="/" className="docs-sidebar-link block text-[12px] py-1">Dictionary</Link></li>
                <li><Link href="/api-docs" className="docs-sidebar-link block text-[12px] py-1">API Reference</Link></li>
                <li><Link href="/about" className="docs-sidebar-link block text-[12px] py-1">About</Link></li>
              </ul>
            </div>

            <div style={{ borderTop: "1px solid var(--line)", paddingTop: "1.5rem" }}>
              <p className="text-[10px] uppercase tracking-[0.18em] mb-3" style={{ color: "var(--muted-soft)" }}>
                About the data
              </p>
              <p className="text-[11px] leading-relaxed" style={{ color: "var(--muted-soft)" }}>
                1,356 terms published by{" "}
                <a
                  href="https://www.rwandaheritage.gov.rw/"
                  target="_blank"
                  rel="noopener noreferrer"
                  className="docs-sidebar-link"
                >
                  RCHA
                </a>{" "}
                (2026). Entries were auto-extracted from PDF — corrections welcome.
              </p>
            </div>

          </nav>
        </div>
      </aside>

      {/* ── Main content ───────────────────────────────────────────────── */}
      <main className="flex-1 min-w-0 px-5 sm:px-8 py-8 pb-24">

        {/* Mobile back link */}
        <Link
          href="/"
          className="lg:hidden inline-flex items-center gap-1.5 text-[11px] uppercase tracking-[0.14em] mb-6 transition-colors"
          style={{ color: "var(--muted-soft)" }}
        >
          <svg width="12" height="12" fill="none" stroke="currentColor" viewBox="0 0 24 24">
            <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M15 19l-7-7 7-7" />
          </svg>
          Back
        </Link>

        <div className="mb-7">
          <h1
            className="font-display font-[700] leading-[0.9] tracking-tight mb-3"
            style={{ fontSize: "clamp(2.2rem, 6vw, 3.2rem)", color: "var(--foreground)" }}
          >
            {isApiKeyRotation ? "Request API key rotation" : "Submit a correction"}
          </h1>
          <p className="text-[13px] leading-relaxed max-w-md" style={{ color: "var(--muted)" }}>
            {isApiKeyRotation
              ? "Already have a key but need it rotated? Use this form and we will review the request tied to your registered account."
              : "Found an error or want to suggest a new term? This independent project reviews each submission. It is not affiliated with RCHA, so it cannot change the official publication."}
          </p>
        </div>

        <div
          className="rounded-xl p-6 sm:p-8 max-w-2xl"
          style={{ background: "var(--panel)", border: "1px solid var(--line)" }}
        >
          <ContactForm />
        </div>

      </main>
    </div>
  );
}
