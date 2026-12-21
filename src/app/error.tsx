"use client";

import Link from "next/link";

export default function Error({
  error,
  reset,
}: {
  error: Error & { digest?: string };
  reset: () => void;
}) {
  return (
    <main className="flex-1 flex flex-col items-center justify-center px-4 py-16 text-center">
      <p
        className="text-[11px] uppercase tracking-[0.18em] mb-4"
        style={{ color: "var(--muted-soft)" }}
      >
        Server Error
      </p>

      <h1
        className="font-display font-[700] leading-none tracking-tight mb-4"
        style={{ fontSize: "clamp(6rem, 20vw, 12rem)", color: "var(--foreground)" }}
      >
        500
      </h1>

      <div
        className="w-10 h-px mb-6 mx-auto"
        style={{ background: "var(--accent)" }}
      />

      <p
        className="text-[14px] max-w-sm leading-relaxed mb-2"
        style={{ color: "var(--muted)" }}
      >
        Something went wrong on our end.
      </p>

      {error.digest && (
        <p
          className="text-[11px] mb-8 font-mono"
          style={{ color: "var(--muted-soft)" }}
        >
          Error ID: {error.digest}
        </p>
      )}

      {!error.digest && <div className="mb-8" />}

      <div className="flex items-center gap-3">
        <button
          onClick={reset}
          className="inline-flex items-center gap-2 text-[11px] uppercase tracking-[0.1em] font-semibold px-4 py-2 transition-colors cursor-pointer"
          style={{ background: "var(--accent)", color: "var(--background)" }}
        >
          Try again
        </button>
        <Link
          href="/"
          className="inline-flex items-center gap-2 text-[11px] uppercase tracking-[0.1em] font-semibold px-4 py-2 transition-colors"
          style={{
            border: "1px solid var(--line)",
            color: "var(--muted)",
          }}
        >
          <svg width="12" height="12" fill="none" stroke="currentColor" viewBox="0 0 24 24">
            <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M15 19l-7-7 7-7" />
          </svg>
          Back to Dictionary
        </Link>
      </div>
    </main>
  );
}
