"use client";

import { useState } from "react";

export type LangSample = { label: string; code: string };
export type ResponseSample = { status: string; label: string; code: string };

export function LanguagePanel({
  method,
  url,
  samples,
  responses,
}: {
  method: string;
  url: string;
  samples: LangSample[];
  responses: ResponseSample[];
}) {
  const [lang, setLang] = useState(0);
  const [resp, setResp] = useState(0);
  const [copied, setCopied] = useState(false);

  function copy(text: string) {
    navigator.clipboard.writeText(text).then(() => {
      setCopied(true);
      setTimeout(() => setCopied(false), 1500);
    });
  }

  const methodColor: Record<string, string> = {
    GET: "#22C55E",
    POST: "#F59E0B",
    PUT: "#3B82F6",
    DELETE: "#EF4444",
  };

  return (
    <div className="space-y-4">
      {/* Endpoint URL bar */}
      <div
        className="rounded-lg overflow-hidden"
        style={{ border: "1px solid var(--line)", background: "var(--background)" }}
      >
        <div
          className="px-4 py-2.5 flex items-center gap-3"
          style={{ borderBottom: "1px solid var(--line)", background: "var(--panel-soft)" }}
        >
          <span
            className="text-[10px] font-semibold px-2 py-0.5 rounded uppercase tracking-wider"
            style={{
              background: methodColor[method] ?? "var(--accent)",
              color: "#0F172A",
            }}
          >
            {method}
          </span>
          <code
            className="text-[12px] flex-1 overflow-x-auto"
            style={{ color: "var(--foreground)", fontFamily: "var(--font-mono)" }}
          >
            {url}
          </code>
          <button
            onClick={() => copy(`${method} ${url}`)}
            className="text-[10px] uppercase tracking-[0.1em] px-2 py-1"
            style={{
              color: copied ? "var(--accent)" : "var(--muted-soft)",
              background: "transparent",
              border: "none",
              cursor: "pointer",
              fontFamily: "var(--font-mono)",
            }}
          >
            {copied ? "✓" : "Copy"}
          </button>
        </div>

        {/* Try it button (visual only) */}
        <a
          href={`${url}`}
          target="_blank"
          rel="noopener noreferrer"
          className="block w-full text-center py-2.5 text-[11px] uppercase tracking-[0.12em] font-semibold"
          style={{
            background: "var(--accent-wash)",
            color: "var(--accent-strong)",
            cursor: "pointer",
          }}
        >
          Try It →
        </a>
      </div>

      {/* Language code panel */}
      <div
        className="rounded-lg overflow-hidden text-[12px]"
        style={{ background: "var(--background)", border: "1px solid var(--line)" }}
      >
        <div
          className="flex items-center justify-between px-3"
          style={{ borderBottom: "1px solid var(--line)", background: "var(--panel-soft)" }}
        >
          <div className="flex overflow-x-auto">
            {samples.map((s, i) => (
              <button
                key={s.label}
                onClick={() => setLang(i)}
                className="px-3 py-2.5 text-[11px] uppercase tracking-[0.1em] transition-colors border-b-2 -mb-px whitespace-nowrap"
                style={{
                  borderBottomColor: lang === i ? "var(--accent)" : "transparent",
                  color: lang === i ? "var(--foreground)" : "var(--muted-soft)",
                  background: "transparent",
                  cursor: "pointer",
                  fontFamily: "var(--font-mono)",
                }}
              >
                {s.label}
              </button>
            ))}
          </div>
          <button
            onClick={() => copy(samples[lang].code)}
            className="text-[10px] uppercase tracking-[0.1em] px-2 py-1"
            style={{
              color: "var(--muted-soft)",
              background: "transparent",
              border: "none",
              cursor: "pointer",
              fontFamily: "var(--font-mono)",
            }}
          >
            Copy
          </button>
        </div>
        <pre
          className="p-4 overflow-x-auto leading-relaxed m-0"
          style={{ color: "var(--muted)", whiteSpace: "pre", maxHeight: "340px" }}
        >
          <code>{samples[lang].code}</code>
        </pre>
      </div>

      {/* Response panel */}
      {responses.length > 0 && (
        <div>
          <p
            className="text-[10px] uppercase tracking-[0.18em] mb-2"
            style={{ color: "var(--muted-soft)" }}
          >
            Response
          </p>
          <div
            className="rounded-lg overflow-hidden text-[12px]"
            style={{ background: "var(--background)", border: "1px solid var(--line)" }}
          >
            <div
              className="flex items-center px-3"
              style={{
                borderBottom: "1px solid var(--line)",
                background: "var(--panel-soft)",
              }}
            >
              {responses.map((r, i) => {
                const isOk = r.status.startsWith("2");
                return (
                  <button
                    key={r.status}
                    onClick={() => setResp(i)}
                    className="px-3 py-2.5 text-[11px] tracking-[0.06em] transition-colors border-b-2 -mb-px flex items-center gap-1.5"
                    style={{
                      borderBottomColor: resp === i ? "var(--accent)" : "transparent",
                      color: resp === i ? "var(--foreground)" : "var(--muted-soft)",
                      background: "transparent",
                      cursor: "pointer",
                      fontFamily: "var(--font-mono)",
                    }}
                  >
                    <span
                      style={{
                        color: isOk ? "#22C55E" : "#EF4444",
                        fontWeight: 600,
                      }}
                    >
                      {r.status}
                    </span>
                    <span>{r.label}</span>
                  </button>
                );
              })}
            </div>
            <pre
              className="p-4 overflow-x-auto leading-relaxed m-0"
              style={{ color: "var(--muted)", whiteSpace: "pre", maxHeight: "320px" }}
            >
              <code>{responses[resp].code}</code>
            </pre>
          </div>
        </div>
      )}
    </div>
  );
}
