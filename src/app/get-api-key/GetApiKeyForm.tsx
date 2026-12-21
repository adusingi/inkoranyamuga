"use client";

import { FormEvent, useState } from "react";
import Link from "next/link";

type State =
  | { status: "idle" }
  | { status: "loading" }
  | { status: "success"; keyPrefix: string; email: string }
  | { status: "exists" }
  | { status: "error"; message: string };

export default function GetApiKeyForm({
  email,
  suggestedName,
}: {
  email: string;
  suggestedName: string;
}) {
  const [name, setName] = useState(suggestedName);
  const [state, setState] = useState<State>({ status: "idle" });

  async function handleSubmit(e: FormEvent) {
    e.preventDefault();
    setState({ status: "loading" });

    try {
      const res = await fetch("/api/keys/request", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ name }),
      });
      const data = await res.json();

      if (!res.ok) {
        setState({ status: "error", message: data.error ?? "Something went wrong." });
        return;
      }

      if (data.message?.includes("already exists")) {
        setState({ status: "exists" });
        return;
      }

      setState({ status: "success", keyPrefix: data.keyPrefix, email });
    } catch {
      setState({ status: "error", message: "Network error. Please try again." });
    }
  }

  if (state.status === "success") {
    return <SuccessCard keyPrefix={state.keyPrefix} email={state.email} />;
  }

  if (state.status === "exists") {
    return <ExistsCard email={email} />;
  }

  return (
    <div
      className="rounded-2xl p-6 sm:p-8"
      style={{ background: "var(--panel)", border: "1px solid var(--line)" }}
    >
      <form onSubmit={handleSubmit} className="space-y-5">
        <div>
          <label
            htmlFor="email"
            className="block text-[11px] uppercase tracking-[0.14em] mb-2"
            style={{ color: "var(--muted-soft)" }}
          >
            Registered email
          </label>
          <input
            id="email"
            type="email"
            value={email}
            readOnly
            disabled
            className="w-full px-4 py-2.5 text-[13px]"
            style={{
              background: "var(--background)",
              border: "1px solid var(--line)",
              color: "var(--muted)",
            }}
          />
          <p className="mt-1.5 text-[11px]" style={{ color: "var(--muted-soft)" }}>
            Your API key will be issued only to this signed-in WorkOS account.
          </p>
        </div>

        <div>
          <label
            htmlFor="name"
            className="block text-[11px] uppercase tracking-[0.14em] mb-2"
            style={{ color: "var(--muted-soft)" }}
          >
            Your name or project name
          </label>
          <input
            id="name"
            type="text"
            value={name}
            onChange={e => setName(e.target.value)}
            placeholder="e.g. Research Project"
            required
            minLength={2}
            disabled={state.status === "loading"}
            className="w-full px-4 py-2.5 text-[13px] outline-none transition-colors"
            style={{
              background: "var(--background)",
              border: "1px solid var(--line)",
              color: "var(--foreground)",
            }}
            onFocus={e => (e.currentTarget.style.borderColor = "var(--accent)")}
            onBlur={e => (e.currentTarget.style.borderColor = "var(--line)")}
          />
        </div>

        {state.status === "error" && (
          <p
            className="text-[12px] px-4 py-3 rounded"
            style={{ background: "rgba(239,68,68,0.08)", color: "#f87171", border: "1px solid rgba(239,68,68,0.2)" }}
          >
            {state.message}
          </p>
        )}

        <button
          type="submit"
          disabled={state.status === "loading"}
          className="w-full py-2.5 text-[12px] uppercase tracking-[0.12em] font-semibold transition-colors"
          style={{
            background: state.status === "loading" ? "var(--accent-wash)" : "var(--accent)",
            color: state.status === "loading" ? "var(--accent-strong)" : "var(--background)",
            cursor: state.status === "loading" ? "not-allowed" : "pointer",
            border: "none",
          }}
        >
          {state.status === "loading" ? "Generating…" : "Generate API Key"}
        </button>
      </form>
    </div>
  );
}

function SuccessCard({ keyPrefix, email }: { keyPrefix: string; email: string }) {
  return (
    <div
      className="rounded-2xl p-6 sm:p-8 space-y-5"
      style={{ background: "var(--panel)", border: "1px solid var(--line)" }}
    >
      <div className="flex items-center gap-3">
        <div
          className="w-9 h-9 rounded-full flex items-center justify-center flex-shrink-0"
          style={{ background: "var(--accent-wash)" }}
        >
          <svg width="16" height="16" fill="none" stroke="var(--accent)" viewBox="0 0 24 24">
            <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2.5} d="M5 13l4 4L19 7" />
          </svg>
        </div>
        <div>
          <p className="text-[14px] font-semibold" style={{ color: "var(--foreground)" }}>
            Key sent — check your inbox
          </p>
          <p className="text-[12px]" style={{ color: "var(--muted-soft)" }}>{email}</p>
        </div>
      </div>

      <div
        className="rounded p-4"
        style={{ background: "var(--background)", border: "1px solid var(--line)" }}
      >
        <p className="text-[10px] uppercase tracking-[0.14em] mb-2" style={{ color: "var(--muted-soft)" }}>
          Key prefix (for reference)
        </p>
        <code className="text-[13px]" style={{ color: "var(--accent)" }}>
          {keyPrefix}…
        </code>
      </div>

      <p className="text-[12px]" style={{ color: "var(--muted)" }}>
        The email includes your full key and quick-start code examples.
        If you don&apos;t see it within a minute, check your spam folder.
      </p>

      <Link
        href="/api-docs"
        className="inline-flex items-center gap-2 text-[12px] uppercase tracking-[0.12em] transition-colors"
        style={{ color: "var(--accent)" }}
      >
        View API documentation
        <svg width="12" height="12" fill="none" stroke="currentColor" viewBox="0 0 24 24">
          <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M9 5l7 7-7 7" />
        </svg>
      </Link>
    </div>
  );
}

function ExistsCard({ email }: { email: string }) {
  return (
    <div
      className="rounded-2xl p-6 sm:p-8 space-y-4"
      style={{ background: "var(--panel)", border: "1px solid var(--line)" }}
    >
      <p className="text-[14px] font-semibold" style={{ color: "var(--foreground)" }}>
        Key already exists for this account
      </p>
      <p className="text-[13px]" style={{ color: "var(--muted)" }}>
        An active API key is already associated with <strong style={{ color: "var(--foreground)" }}>{email}</strong>.
        Check your original welcome email. If you&apos;ve lost your key, contact us to rotate it.
      </p>
      <Link
        href={`/contact?mode=api-key-rotation&email=${encodeURIComponent(email)}`}
        className="inline-flex items-center gap-2 text-[12px] uppercase tracking-[0.12em] transition-colors"
        style={{ color: "var(--accent)" }}
      >
        Contact us to rotate key
        <svg width="12" height="12" fill="none" stroke="currentColor" viewBox="0 0 24 24">
          <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M9 5l7 7-7 7" />
        </svg>
      </Link>
    </div>
  );
}
