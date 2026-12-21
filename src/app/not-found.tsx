import Link from "next/link";
import type { Metadata } from "next";

export const metadata: Metadata = {
  title: "404 — Inkoranyamuga",
};

export default function NotFound() {
  return (
    <main className="flex-1 flex flex-col items-center justify-center px-4 py-16 text-center">
      <p
        className="text-[11px] uppercase tracking-[0.18em] mb-4"
        style={{ color: "var(--muted-soft)" }}
      >
        Error
      </p>

      <h1
        className="font-display font-[700] leading-none tracking-tight mb-4"
        style={{ fontSize: "clamp(6rem, 20vw, 12rem)", color: "var(--foreground)" }}
      >
        404
      </h1>

      <div
        className="w-10 h-px mb-6 mx-auto"
        style={{ background: "var(--accent)" }}
      />

      <p
        className="text-[14px] max-w-sm leading-relaxed mb-8"
        style={{ color: "var(--muted)" }}
      >
        The page you&apos;re looking for doesn&apos;t exist or has been moved.
      </p>

      <Link
        href="/"
        className="inline-flex items-center gap-2 text-[11px] uppercase tracking-[0.1em] font-semibold px-4 py-2 transition-colors"
        style={{ background: "var(--accent)", color: "var(--background)" }}
      >
        <svg width="12" height="12" fill="none" stroke="currentColor" viewBox="0 0 24 24">
          <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M15 19l-7-7 7-7" />
        </svg>
        Back to Dictionary
      </Link>
    </main>
  );
}
