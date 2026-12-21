"use client";

import Link from "next/link";
import { usePathname } from "next/navigation";

type Item = { href: string; label: string; method?: string };
type Group = { title: string; items: Item[] };

const GROUPS: Group[] = [
  {
    title: "Getting Started",
    items: [
      { href: "/api-docs", label: "Introduction" },
      { href: "/api-docs/reference/authentication", label: "Authentication" },
      { href: "/api-docs/reference/rate-limits", label: "Rate Limits" },
      { href: "/api-docs/reference/errors", label: "Errors" },
      { href: "/api-docs/reference/changelog", label: "Changelog" },
    ],
  },
  {
    title: "Terms",
    items: [
      { href: "/api-docs/reference/list-terms", label: "List Terms", method: "GET" },
      { href: "/api-docs/reference/get-term", label: "Get Term Details", method: "GET" },
      { href: "/api-docs/reference/search-terms", label: "Search Terms", method: "GET" },
    ],
  },
  {
    title: "Domains",
    items: [
      { href: "/api-docs/reference/list-domains", label: "List Domains", method: "GET" },
    ],
  },
];

export function Sidebar() {
  const pathname = usePathname();

  return (
    <aside
      className="hidden lg:block w-64 flex-shrink-0"
      style={{ borderRight: "1px solid var(--line)" }}
    >
      <div
        className="sticky top-14 overflow-y-auto"
        style={{ height: "calc(100vh - 56px)" }}
      >
        <nav className="p-5 space-y-7">
          {GROUPS.map((group) => (
            <div key={group.title}>
              <p
                className="text-[10px] uppercase tracking-[0.18em] mb-3"
                style={{ color: "var(--muted-soft)" }}
              >
                {group.title}
              </p>
              <ul className="space-y-0.5">
                {group.items.map((it) => {
                  const active = pathname === it.href;
                  return (
                    <li key={it.href}>
                      <Link
                        href={it.href}
                        className="flex items-center gap-2 px-2 py-1.5 rounded text-[12px] transition-colors"
                        style={{
                          background: active ? "var(--accent-wash)" : "transparent",
                          color: active ? "var(--accent-strong)" : "var(--muted)",
                        }}
                      >
                        {it.method && (
                          <span
                            className="text-[9px] font-semibold uppercase tracking-wider px-1.5 py-0.5 rounded"
                            style={{
                              background: active
                                ? "var(--accent)"
                                : "var(--panel-soft)",
                              color: active
                                ? "var(--background)"
                                : "var(--muted-soft)",
                              minWidth: "32px",
                              textAlign: "center",
                            }}
                          >
                            {it.method}
                          </span>
                        )}
                        <span>{it.label}</span>
                      </Link>
                    </li>
                  );
                })}
              </ul>
            </div>
          ))}

          <div
            className="pt-4"
            style={{ borderTop: "1px solid var(--line)" }}
          >
            <Link
              href="/get-api-key"
              className="block w-full text-center py-2 text-[11px] uppercase tracking-[0.12em] font-semibold transition-colors"
              style={{
                background: "var(--accent)",
                color: "var(--background)",
              }}
            >
              Get API Key
            </Link>
          </div>
        </nav>
      </div>
    </aside>
  );
}
