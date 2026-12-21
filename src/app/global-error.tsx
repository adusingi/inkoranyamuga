"use client";

import Link from "next/link";

export default function GlobalError({
  error,
  reset,
}: {
  error: Error & { digest?: string };
  reset: () => void;
}) {
  return (
    <html lang="en">
      <head>
        <title>500 — Inkoranyamuga</title>
        <style>{`
          *, *::before, *::after { box-sizing: border-box; }
          html, body {
            min-height: 100%;
            margin: 0;
            background: #0F172A;
            color: #F1F5F9;
            font-family: "Inconsolata", "Courier New", monospace;
            font-size: 14px;
            line-height: 1.5;
            -webkit-font-smoothing: antialiased;
          }
          main {
            min-height: 100svh;
            display: flex;
            flex-direction: column;
            align-items: center;
            justify-content: center;
            padding: 4rem 1rem;
            text-align: center;
          }
          .eyebrow {
            font-size: 11px;
            text-transform: uppercase;
            letter-spacing: 0.18em;
            color: #64748B;
            margin-bottom: 1rem;
          }
          .code {
            font-family: "Cormorant Garamond", Georgia, serif;
            font-weight: 700;
            font-size: clamp(6rem, 20vw, 12rem);
            line-height: 1;
            color: #F1F5F9;
            margin: 0 0 1rem;
          }
          .divider {
            width: 2.5rem;
            height: 1px;
            background: #22C55E;
            margin: 0 auto 1.5rem;
          }
          .message {
            font-size: 14px;
            max-width: 24rem;
            line-height: 1.6;
            color: #94A3B8;
            margin-bottom: 0.5rem;
          }
          .digest {
            font-size: 11px;
            color: #64748B;
            margin-bottom: 2rem;
          }
          .spacer { margin-bottom: 2rem; }
          .actions {
            display: flex;
            align-items: center;
            gap: 0.75rem;
          }
          .btn-primary {
            display: inline-flex;
            align-items: center;
            gap: 0.5rem;
            font-size: 11px;
            text-transform: uppercase;
            letter-spacing: 0.1em;
            font-weight: 600;
            padding: 0.5rem 1rem;
            background: #22C55E;
            color: #0F172A;
            border: none;
            cursor: pointer;
            font-family: inherit;
          }
          .btn-secondary {
            display: inline-flex;
            align-items: center;
            gap: 0.5rem;
            font-size: 11px;
            text-transform: uppercase;
            letter-spacing: 0.1em;
            font-weight: 600;
            padding: 0.5rem 1rem;
            border: 1px solid #253346;
            color: #94A3B8;
            text-decoration: none;
          }
        `}</style>
      </head>
      <body>
        <main>
          <p className="eyebrow">Critical Error</p>
          <h1 className="code">500</h1>
          <div className="divider" />
          <p className="message">
            An unexpected error occurred. Please try again or return to the dictionary.
          </p>
          {error.digest ? (
            <p className="digest">Error ID: {error.digest}</p>
          ) : (
            <div className="spacer" />
          )}
          <div className="actions">
            <button className="btn-primary" onClick={reset}>
              Try again
            </button>
            <Link className="btn-secondary" href="/">
              <svg width="12" height="12" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                <path strokeLinecap="round" strokeLinejoin="round" strokeWidth="2" d="M15 19l-7-7 7-7" />
              </svg>
              Back to Dictionary
            </Link>
          </div>
        </main>
      </body>
    </html>
  );
}
