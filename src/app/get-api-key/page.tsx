"use client";

import Link from "next/link";
import { useEffect, useState } from "react";
import GetApiKeyForm from "./GetApiKeyForm";

type SessionUser = {
  email: string;
  firstName?: string | null;
  lastName?: string | null;
  emailVerified: boolean;
};

function getDisplayName(user: SessionUser) {
  const fullName = [user.firstName, user.lastName].filter(Boolean).join(" ").trim();
  if (fullName) return fullName;
  return user.email.split("@")[0] ?? "Registered user";
}

export default function GetApiKeyPage() {
  const [state, setState] = useState<
    | { status: "loading" }
    | { status: "signed_out" }
    | { status: "needs_verification"; user: SessionUser }
    | { status: "ready"; user: SessionUser }
    | { status: "error"; message: string }
  >({ status: "loading" });

  useEffect(() => {
    let cancelled = false;

    async function loadSession() {
      try {
        const res = await fetch("/auth/me", { credentials: "include" });

        if (res.status === 401) {
          if (!cancelled) setState({ status: "signed_out" });
          return;
        }

        const data = await res.json();

        if (!res.ok) {
          if (!cancelled) {
            setState({ status: "error", message: data.error ?? "Failed to check registration status." });
          }
          return;
        }

        const user = data.user as SessionUser;
        if (!cancelled) {
          setState(user.emailVerified ? { status: "ready", user } : { status: "needs_verification", user });
        }
      } catch {
        if (!cancelled) {
          setState({ status: "error", message: "Network error. Please refresh and try again." });
        }
      }
    }

    loadSession();

    return () => {
      cancelled = true;
    };
  }, []);

  return (
    <main className="max-w-xl mx-auto w-full px-4 pt-8 pb-16">
      <Link
        href="/api-docs"
        className="inline-flex items-center gap-1.5 text-[11px] uppercase tracking-[0.14em] mb-6 transition-colors"
        style={{ color: "var(--muted-soft)" }}
      >
        <svg width="12" height="12" fill="none" stroke="currentColor" viewBox="0 0 24 24">
          <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M15 19l-7-7 7-7" />
        </svg>
        API Docs
      </Link>

      <h1
        className="font-display font-[700] leading-[0.9] tracking-tight mb-2"
        style={{ fontSize: "clamp(2rem, 6vw, 2.8rem)", color: "var(--foreground)" }}
      >
        Get an API Key
      </h1>
      <p className="text-[13px] mb-8" style={{ color: "var(--muted)" }}>
        Free access to the Kinyarwanda IT dictionary. 30 requests/minute. Registration required.
      </p>

      {state.status === "loading" ? (
        <LoadingCard />
      ) : state.status === "signed_out" ? (
        <AuthRequiredCard />
      ) : state.status === "needs_verification" ? (
        <EmailVerificationCard email={state.user.email} />
      ) : state.status === "ready" ? (
        <GetApiKeyForm
          email={state.user.email}
          suggestedName={getDisplayName(state.user)}
        />
      ) : (
        <ErrorCard message={state.message} />
      )}
    </main>
  );
}

function LoadingCard() {
  return (
    <div
      className="rounded-2xl p-6 sm:p-8"
      style={{ background: "var(--panel)", border: "1px solid var(--line)" }}
    >
      <p className="text-[13px]" style={{ color: "var(--muted)" }}>
        Checking registration status…
      </p>
    </div>
  );
}

function AuthRequiredCard() {
  return (
    <div
      className="rounded-2xl p-6 sm:p-8 space-y-5"
      style={{ background: "var(--panel)", border: "1px solid var(--line)" }}
    >
      <div className="space-y-2">
        <p className="text-[15px] font-semibold" style={{ color: "var(--foreground)" }}>
          Create an account before requesting a key
        </p>
        <p className="text-[13px]" style={{ color: "var(--muted)" }}>
          API keys are now issued only to registered users. Sign up or sign in with WorkOS,
          then come back here to request a key tied to your verified email address.
        </p>
      </div>

      <div
        className="rounded p-4"
        style={{ background: "var(--background)", border: "1px solid var(--line)" }}
      >
        <p className="text-[10px] uppercase tracking-[0.14em] mb-2" style={{ color: "var(--muted-soft)" }}>
          Why this changed
        </p>
        <p className="text-[12px]" style={{ color: "var(--muted)" }}>
          Open email-based issuance was too easy to abuse. Registration gives us a real identity
          step before we send credentials.
        </p>
      </div>

      <div className="flex flex-col sm:flex-row gap-3">
        <a
          href="/auth/login?mode=sign-up&next=/get-api-key"
          className="flex-1 py-2.5 text-center text-[12px] uppercase tracking-[0.12em] font-semibold"
          style={{ background: "var(--accent)", color: "var(--background)" }}
        >
          Sign up
        </a>
        <a
          href="/auth/login?mode=sign-in&next=/get-api-key"
          className="flex-1 py-2.5 text-center text-[12px] uppercase tracking-[0.12em] font-semibold"
          style={{ background: "var(--panel-elevated, var(--background))", color: "var(--foreground)", border: "1px solid var(--line)" }}
        >
          Sign in
        </a>
      </div>
    </div>
  );
}

function EmailVerificationCard({ email }: { email: string }) {
  return (
    <div
      className="rounded-2xl p-6 sm:p-8 space-y-4"
      style={{ background: "var(--panel)", border: "1px solid var(--line)" }}
    >
      <p className="text-[15px] font-semibold" style={{ color: "var(--foreground)" }}>
        Verify your email before requesting a key
      </p>
      <p className="text-[13px]" style={{ color: "var(--muted)" }}>
        Your WorkOS account is signed in as <strong style={{ color: "var(--foreground)" }}>{email}</strong>,
        but the email address is not marked verified yet. Complete verification, then refresh this page.
      </p>
    </div>
  );
}

function ErrorCard({ message }: { message: string }) {
  return (
    <div
      className="rounded-2xl p-6 sm:p-8"
      style={{ background: "var(--panel)", border: "1px solid var(--line)" }}
    >
      <p
        className="text-[12px] px-4 py-3 rounded"
        style={{ background: "rgba(239,68,68,0.08)", color: "#f87171", border: "1px solid rgba(239,68,68,0.2)" }}
      >
        {message}
      </p>
    </div>
  );
}
