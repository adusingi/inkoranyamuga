"use client";

import { useState, useEffect, useCallback, useRef } from "react";
import { useSearchParams } from "next/navigation";
import Link from "next/link";
import type { SearchEntry } from "@/lib/search";
import { EntryCard } from "./entry-card";
import { FontSizeControl } from "./FontSizeControl";

interface SearchResult {
  data: SearchEntry[];
  total: number;
  page: number;
  limit: number;
}

interface Domain {
  id: number;
  name: string;
}

const LETTERS = [
  "A","B","C","D","E",
  "F","G","H","I","J",
  "K","L","M","N","O",
  "P","Q","R","S","T",
  "U","V","W","X","Y",
  "Z",
];

export function SearchBox() {
  const searchParams = useSearchParams();

  const [query, setQuery]   = useState(searchParams.get("q") ?? "");
  const [letter, setLetter] = useState("ALL");
  const [domain, setDomain] = useState(searchParams.get("domain") ?? "");
  const [domains, setDomains] = useState<Domain[]>([]);
  const [result, setResult] = useState<SearchResult | null>(null);
  const [loading, setLoading] = useState(false);
  const [page, setPage] = useState(1);

  const debounceRef = useRef<ReturnType<typeof setTimeout> | null>(null);

  useEffect(() => {
    fetch("/api/internal/domains")
      .then(r => r.json())
      .then((data: { data: Domain[] }) => setDomains(data.data))
      .catch(() => {});
  }, []);

  const doSearch = useCallback(async (q: string, l: string, d: string, p: number) => {
    setLoading(true);
    try {
      const params = new URLSearchParams();
      if (q) {
        params.set("q", q);
      } else if (l && l !== "ALL") {
        params.set("letter", l);
      }
      if (d) params.set("domain", d);
      params.set("page", String(p));
      params.set("limit", "20");
      const res = await fetch(`/api/internal/terms?${params.toString()}`);
      setResult(await res.json());
    } catch {
      // silent
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    if (debounceRef.current) clearTimeout(debounceRef.current);
    debounceRef.current = setTimeout(() => {
      doSearch(query, letter, domain, 1);
    }, 250);
    return () => { if (debounceRef.current) clearTimeout(debounceRef.current); };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [query, domain]);

  useEffect(() => {
    const timeout = setTimeout(() => {
      doSearch(query, letter, domain, 1);
    }, 0);
    return () => clearTimeout(timeout);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [letter]);

  const isFirstRender = useRef(true);
  useEffect(() => {
    if (isFirstRender.current) { isFirstRender.current = false; return; }
    doSearch(query, letter, domain, page);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [page]);

  function pickLetter(l: string) {
    setPage(1);
    setLetter(l);
    setQuery("");
  }

  const totalPages = result ? Math.ceil(result.total / (result.limit || 20)) : 0;

  const activeLetter = !query ? letter : "ALL";

  return (
    <div className="flex w-full">

      {/* ── Sidebar ──────────────────────────────────────────────────────── */}
      <aside
        className="hidden lg:block w-56 flex-shrink-0"
        style={{ borderRight: "1px solid var(--line)" }}
      >
        <div
          className="sticky top-14 overflow-y-auto"
          style={{ height: "calc(100vh - 56px)" }}
        >
          <nav className="p-5 space-y-6">

            {/* Brand */}
            <div>
              <span
                className="inline-flex items-center rounded-full px-2.5 py-0.5 text-[10px] font-semibold uppercase tracking-widest"
                style={{ background: "var(--accent-wash)", color: "var(--accent-strong)" }}
              >
                1,356 terms
              </span>
              <p className="text-[11px] mt-2 leading-snug" style={{ color: "var(--muted-soft)" }}>
                Kinyarwanda · English · Français
              </p>
            </div>

            {/* Alphabet */}
            <div>
              <p className="text-[10px] uppercase tracking-[0.18em] mb-3" style={{ color: "var(--muted-soft)" }}>
                Browse
              </p>
              <div className="grid grid-cols-5 gap-1">
                {LETTERS.map(l => {
                  const active = activeLetter === l;
                  return (
                    <button
                      key={l}
                      onClick={() => pickLetter(l)}
                      className="h-7 text-[11px] font-medium transition-colors"
                      style={{
                        borderRadius: "4px",
                        border: `1px solid ${active ? "var(--accent)" : "var(--line)"}`,
                        background: active ? "var(--accent-wash)" : "transparent",
                        color: active ? "var(--accent-strong)" : "var(--muted)",
                        cursor: "pointer",
                      }}
                    >
                      {l}
                    </button>
                  );
                })}
                {/* ALL — spans last column row */}
                <button
                  onClick={() => pickLetter("ALL")}
                  className="col-span-5 h-7 text-[10px] uppercase tracking-[0.1em] font-medium transition-colors mt-0.5"
                  style={{
                    borderRadius: "4px",
                    border: `1px solid ${activeLetter === "ALL" ? "var(--accent)" : "var(--line)"}`,
                    background: activeLetter === "ALL" ? "var(--accent-wash)" : "transparent",
                    color: activeLetter === "ALL" ? "var(--accent-strong)" : "var(--muted-soft)",
                    cursor: "pointer",
                  }}
                >
                  All
                </button>
              </div>
            </div>

            {/* Domain */}
            {domains.length > 0 && (
              <div>
                <p className="text-[10px] uppercase tracking-[0.18em] mb-3" style={{ color: "var(--muted-soft)" }}>
                  Domain
                </p>
                <select
                  value={domain}
                  onChange={e => { setDomain(e.target.value); setPage(1); }}
                  className="w-full text-[11px] py-2 px-2.5 outline-none appearance-none"
                  style={{
                    border: "1px solid var(--line)",
                    borderRadius: "4px",
                    background: "var(--panel-soft)",
                    color: domain ? "var(--foreground)" : "var(--muted-soft)",
                    fontFamily: "var(--font-mono)",
                  }}
                >
                  <option value="">All domains</option>
                  {domains.map(d => (
                    <option key={d.id} value={d.name}>{d.name}</option>
                  ))}
                </select>
                {domain && (
                  <button
                    onClick={() => {
                      setPage(1);
                      setDomain("");
                    }}
                    className="mt-2 text-[10px] uppercase tracking-[0.1em] transition-colors"
                    style={{ color: "var(--muted-soft)", background: "none", border: "none", cursor: "pointer", padding: 0 }}
                  >
                    Clear filter
                  </button>
                )}
              </div>
            )}

            {/* Links */}
            <div className="pt-2 space-y-2" style={{ borderTop: "1px solid var(--line)" }}>
              <Link href="/api-docs" className="docs-sidebar-link block text-[12px] py-0.5">
                API Reference
              </Link>
              <Link href="/get-api-key" className="docs-sidebar-link block text-[12px] py-0.5">
                Get API Key
              </Link>
              <Link href="/about" className="docs-sidebar-link block text-[12px] py-0.5">
                About
              </Link>
            </div>

          </nav>
        </div>
      </aside>

      {/* ── Main content ─────────────────────────────────────────────────── */}
      <main className="flex-1 min-w-0 px-5 sm:px-8 py-8 pb-24">

        {/* Hero */}
        <div className="mb-7">
          <h1
            className="font-display font-[700] leading-[0.9] tracking-tight mb-3"
            style={{ fontSize: "clamp(2.2rem, 6vw, 3.2rem)", color: "var(--foreground)" }}
          >
            Inkoranyamuga
          </h1>
          <div className="flex items-center gap-4 flex-wrap">
            <p className="text-[13px] leading-relaxed max-w-md" style={{ color: "var(--muted)" }}>
              Unofficial, searchable edition of the Kinyarwanda IT terminology dictionary published by the Rwanda Cultural Heritage Academy (RCHA).
            </p>
            <FontSizeControl />
          </div>
        </div>

        {/* Search input */}
        <div className="relative mb-5">
          <div className="absolute inset-y-0 left-3.5 flex items-center pointer-events-none">
            <svg width="14" height="14" fill="none" stroke="currentColor" viewBox="0 0 24 24"
              style={{ color: "var(--muted-soft)" }}>
              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2}
                d="M21 21l-6-6m2-5a7 7 0 11-14 0 7 7 0 0114 0z" />
            </svg>
          </div>
          <input
            type="search"
            value={query}
            onChange={e => {
              setPage(1);
              setQuery(e.target.value);
              if (e.target.value) setLetter("ALL");
            }}
            placeholder="Search in Kinyarwanda, English, or French…"
            autoFocus
            className="w-full pl-10 pr-4 py-2.5 text-[13px] outline-none transition-colors"
            style={{
              background: "var(--panel)",
              border: "1px solid var(--line)",
              borderRadius: "6px",
              color: "var(--foreground)",
            }}
            onFocus={e => (e.currentTarget.style.borderColor = "var(--line-strong)")}
            onBlur={e => (e.currentTarget.style.borderColor = "var(--line)")}
            suppressHydrationWarning
          />
          {loading && (
            <div className="absolute inset-y-0 right-3.5 flex items-center">
              <div className="w-3.5 h-3.5 border-2 rounded-full animate-spin"
                style={{ borderColor: "var(--line)", borderTopColor: "var(--accent)" }} />
            </div>
          )}
        </div>

        {/* Mobile: alphabet pills */}
        <div className="lg:hidden flex flex-wrap gap-1 py-3 mb-4"
          style={{ borderTop: "1px solid var(--line)", borderBottom: "1px solid var(--line)" }}>
          {["ALL", ...LETTERS].map(l => {
            const active = activeLetter === l;
            return (
              <button
                key={l}
                onClick={() => pickLetter(l)}
                className="px-[9px] py-[3px] text-[11px] transition-colors"
                style={{
                  borderRadius: "99px",
                  border: `1px solid ${active ? "var(--accent)" : "var(--line)"}`,
                  background: active ? "var(--accent-wash)" : "transparent",
                  color: active ? "var(--accent-strong)" : "var(--muted)",
                  cursor: "pointer",
                }}
              >
                {l}
              </button>
            );
          })}
        </div>

        {/* Mobile: domain filter */}
        {domains.length > 0 && (
          <div className="lg:hidden flex items-center gap-2 mb-5">
            <select
              value={domain}
              onChange={e => { setDomain(e.target.value); setPage(1); }}
              className="text-[12px] py-[6px] px-[10px] outline-none appearance-none"
              style={{
                border: "1px solid var(--line)",
                borderRadius: "6px",
                background: "var(--panel-soft)",
                color: domain ? "var(--foreground)" : "var(--muted-soft)",
                fontFamily: "var(--font-mono)",
              }}
            >
              <option value="">All domains</option>
              {domains.map(d => (
                <option key={d.id} value={d.name}>{d.name}</option>
              ))}
            </select>
            {domain && (
              <button
                onClick={() => {
                  setPage(1);
                  setDomain("");
                }}
                className="text-[11px] uppercase tracking-[0.1em] transition-colors"
                style={{ color: "var(--muted-soft)", background: "none", border: "none", cursor: "pointer" }}
              >
                clear
              </button>
            )}
          </div>
        )}

        {/* Results meta */}
        {result && (
          <p className="text-[11px] uppercase tracking-[0.1em] mb-4" style={{ color: "var(--muted-soft)" }}>
            {result.total === 0
              ? "no results"
              : `${result.total.toLocaleString()} ${result.total === 1 ? "entry" : "entries"}`}
            {query && ` for "${query}"`}
            {!query && letter !== "ALL" && ` · ${letter}`}
            {domain && ` · ${domain}`}
          </p>
        )}

        {/* Results */}
        {result && result.data.length > 0 && (
          <div>
            {result.data.map(entry => (
              <EntryCard key={entry.entry_id} entry={entry} />
            ))}
          </div>
        )}

        {/* Empty state */}
        {result && result.data.length === 0 && (
          <p className="text-[13px] py-10" style={{ color: "var(--muted)" }}>
            No terms found{query ? ` for "${query}"` : ""}.
          </p>
        )}

        {/* Pagination */}
        {totalPages > 1 && (
          <div
            className="flex items-center justify-between mt-8 pt-4"
            style={{ borderTop: "1px solid var(--line)" }}
          >
            <button
              onClick={() => setPage(p => Math.max(1, p - 1))}
              disabled={page <= 1}
              className="text-[11px] uppercase tracking-[0.1em] disabled:opacity-30 disabled:cursor-not-allowed transition-colors"
              style={{ color: "var(--muted)", background: "none", border: "none", cursor: "pointer" }}
            >
              ← prev
            </button>
            <span className="text-[11px]" style={{ color: "var(--muted-soft)" }}>
              {page} / {totalPages}
            </span>
            <button
              onClick={() => setPage(p => Math.min(totalPages, p + 1))}
              disabled={page >= totalPages}
              className="text-[11px] uppercase tracking-[0.1em] disabled:opacity-30 disabled:cursor-not-allowed transition-colors"
              style={{ color: "var(--muted)", background: "none", border: "none", cursor: "pointer" }}
            >
              next →
            </button>
          </div>
        )}

      </main>
    </div>
  );
}
