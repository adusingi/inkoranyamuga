"use client";

import { useState, FormEvent } from "react";
import { useSearchParams } from "next/navigation";

type State = "idle" | "loading" | "success" | { error: string };

function Field({
  label,
  required,
  hint,
  children,
}: {
  label: string;
  required?: boolean;
  hint?: string;
  children: React.ReactNode;
}) {
  return (
    <div>
      <label
        className="flex items-center gap-1.5 text-[11px] uppercase tracking-[0.14em] mb-2"
        style={{ color: "var(--muted-soft)" }}
      >
        {label}
        {required && (
          <span
            className="text-[10px] px-1.5 py-px rounded"
            style={{ background: "var(--accent-wash)", color: "var(--accent-strong)" }}
          >
            required
          </span>
        )}
      </label>
      {children}
      {hint && (
        <p className="mt-1.5 text-[11px]" style={{ color: "var(--muted-soft)" }}>
          {hint}
        </p>
      )}
    </div>
  );
}

const inputStyle = {
  background: "var(--background)",
  border: "1px solid var(--line)",
  borderRadius: "6px",
  color: "var(--foreground)",
  fontFamily: "var(--font-mono)",
} as const;

const focusColor = "var(--line-strong)";
const blurColor = "var(--line)";

export function ContactForm() {
  const searchParams = useSearchParams();
  const mode = searchParams.get("mode");
  const isApiKeyRotation = mode === "api-key-rotation";
  const prefilledEmail = searchParams.get("email") ?? "";

  const [state, setState] = useState<State>("idle");
  const [entryId, setEntryId] = useState("");
  const [suggestedTerm, setSuggestedTerm] = useState("");
  const [name, setName] = useState("");
  const [email, setEmail] = useState(prefilledEmail);
  const [message, setMessage] = useState(
    isApiKeyRotation
      ? "I need to rotate my API key for this account. Please revoke the current key and send instructions for issuing a new one."
      : ""
  );

  const busy = state === "loading";

  async function handleSubmit(e: FormEvent) {
    e.preventDefault();
    setState("loading");

    try {
      const res = await fetch("/api/contact", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({
          name,
          email,
          message,
          entryId,
          suggestedTerm,
          purpose: isApiKeyRotation ? "api_key_rotation" : "dictionary_feedback",
        }),
      });
      const data = await res.json();

      if (!res.ok) {
        setState({ error: data.error ?? "Something went wrong." });
      } else {
        setState("success");
      }
    } catch {
      setState({ error: "Network error. Please try again." });
    }
  }

  if (state === "success") {
    return (
      <div className="space-y-4 py-4">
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
              Message sent
            </p>
            <p className="text-[12px]" style={{ color: "var(--muted-soft)" }}>
              {isApiKeyRotation
                ? "Thank you — we will review your API key rotation request."
                : "Thank you — we'll review your suggestion."}
            </p>
          </div>
        </div>
        <button
          onClick={() => {
            setState("idle");
            setEntryId("");
            setSuggestedTerm("");
            setName("");
            setEmail(prefilledEmail);
            setMessage(
              isApiKeyRotation
                ? "I need to rotate my API key for this account. Please revoke the current key and send instructions for issuing a new one."
                : ""
            );
          }}
          className="text-[12px] uppercase tracking-[0.1em] transition-colors"
          style={{ color: "var(--accent)", background: "none", border: "none", cursor: "pointer", padding: 0 }}
        >
          Submit another
        </button>
      </div>
    );
  }

  return (
    <form onSubmit={handleSubmit} className="space-y-5">

      {!isApiKeyRotation && (
        <div className="grid sm:grid-cols-2 gap-4">
          <Field label="Entry ID" hint="e.g. rcha-it-000001">
            <input
              type="text"
              value={entryId}
              onChange={e => setEntryId(e.target.value)}
              placeholder="rcha-it-000001"
              disabled={busy}
              className="w-full px-3.5 py-2.5 text-[13px] outline-none transition-colors"
              style={inputStyle}
              onFocus={e => (e.currentTarget.style.borderColor = focusColor)}
              onBlur={e => (e.currentTarget.style.borderColor = blurColor)}
            />
          </Field>

          <Field label="Suggested term" hint="Kinyarwanda correction or new term">
            <input
              type="text"
              value={suggestedTerm}
              onChange={e => setSuggestedTerm(e.target.value)}
              placeholder="Kinyarwanda term"
              disabled={busy}
              className="w-full px-3.5 py-2.5 text-[13px] outline-none transition-colors"
              style={inputStyle}
              onFocus={e => (e.currentTarget.style.borderColor = focusColor)}
              onBlur={e => (e.currentTarget.style.borderColor = blurColor)}
            />
          </Field>
        </div>
      )}

      {/* Required fields row */}
      <div className="grid sm:grid-cols-2 gap-4">
        <Field label="Your name" required>
          <input
            type="text"
            value={name}
            onChange={e => setName(e.target.value)}
            placeholder="Name"
            required
            minLength={2}
            disabled={busy}
            className="w-full px-3.5 py-2.5 text-[13px] outline-none transition-colors"
            style={inputStyle}
            onFocus={e => (e.currentTarget.style.borderColor = focusColor)}
            onBlur={e => (e.currentTarget.style.borderColor = blurColor)}
          />
        </Field>

        <Field label="Your email" required>
          <input
            type="email"
            value={email}
            onChange={e => setEmail(e.target.value)}
            placeholder="you@example.com"
            required
            disabled={busy}
            className="w-full px-3.5 py-2.5 text-[13px] outline-none transition-colors"
            style={inputStyle}
            onFocus={e => (e.currentTarget.style.borderColor = focusColor)}
            onBlur={e => (e.currentTarget.style.borderColor = blurColor)}
          />
        </Field>
      </div>

      {/* Message */}
      <Field
        label="Message"
        required
        hint={
          isApiKeyRotation
            ? "Tell us why you need a new key. We will review the request before rotating it."
            : "Describe the correction or new term you'd like to suggest"
        }
      >
        <textarea
          value={message}
          onChange={e => setMessage(e.target.value)}
          placeholder={
            isApiKeyRotation
              ? "Explain why you need your API key rotated..."
              : "Describe the correction or new term in as much detail as possible..."
          }
          required
          minLength={10}
          rows={5}
          disabled={busy}
          className="w-full px-3.5 py-2.5 text-[13px] outline-none transition-colors resize-y"
          style={{ ...inputStyle, minHeight: "120px" }}
          onFocus={e => (e.currentTarget.style.borderColor = focusColor)}
          onBlur={e => (e.currentTarget.style.borderColor = blurColor)}
        />
      </Field>

      {/* Error */}
      {typeof state === "object" && "error" in state && (
        <p
          className="text-[12px] px-4 py-3 rounded"
          style={{
            background: "rgba(239,68,68,0.08)",
            color: "#f87171",
            border: "1px solid rgba(239,68,68,0.2)",
          }}
        >
          {state.error}
        </p>
      )}

      {/* Submit */}
      <div className="flex items-center justify-between pt-1">
        <button
          type="submit"
          disabled={busy}
          className="px-5 py-2.5 text-[12px] uppercase tracking-[0.12em] font-semibold transition-colors"
          style={{
            background: busy ? "var(--accent-wash)" : "var(--accent)",
            color: busy ? "var(--accent-strong)" : "var(--background)",
            border: "none",
            borderRadius: "4px",
            cursor: busy ? "not-allowed" : "pointer",
          }}
        >
          {busy ? "Sending…" : "Send message"}
        </button>
        <p className="text-[11px]" style={{ color: "var(--muted-soft)" }}>
          {isApiKeyRotation ? "Forwarded to the API key support inbox" : "Sent to the maintainers for review"}
        </p>
      </div>

    </form>
  );
}
