"use client";

import { useState } from "react";

type Tab = { label: string; code: string };

export function CodeTabs({ tabs }: { tabs: Tab[] }) {
  const [active, setActive] = useState(0);
  const [copied, setCopied] = useState(false);

  function copy() {
    navigator.clipboard.writeText(tabs[active].code).then(() => {
      setCopied(true);
      setTimeout(() => setCopied(false), 1800);
    });
  }

  return (
    <div
      className="rounded-lg overflow-hidden text-[12px]"
      style={{ background: "var(--background)", border: "1px solid var(--line)" }}
    >
      {/* Tab bar */}
      <div
        className="flex items-center justify-between px-4"
        style={{ borderBottom: "1px solid var(--line)", background: "var(--panel-soft)" }}
      >
        <div className="flex">
          {tabs.map((tab, i) => (
            <button
              key={tab.label}
              onClick={() => setActive(i)}
              className="px-3 py-2.5 text-[11px] uppercase tracking-[0.1em] transition-colors border-b-2 -mb-px"
              style={{
                borderBottomColor: active === i ? "var(--accent)" : "transparent",
                color: active === i ? "var(--foreground)" : "var(--muted-soft)",
                background: "transparent",
                cursor: "pointer",
                fontFamily: "var(--font-mono)",
              }}
            >
              {tab.label}
            </button>
          ))}
        </div>
        <button
          onClick={copy}
          className="text-[10px] uppercase tracking-[0.1em] transition-colors px-2 py-1"
          style={{
            color: copied ? "var(--accent)" : "var(--muted-soft)",
            background: "transparent",
            border: "none",
            cursor: "pointer",
            fontFamily: "var(--font-mono)",
          }}
        >
          {copied ? "Copied!" : "Copy"}
        </button>
      </div>
      {/* Code */}
      <pre
        className="p-5 overflow-x-auto leading-relaxed m-0"
        style={{ color: "var(--muted)", whiteSpace: "pre" }}
      >
        <code>{tabs[active].code}</code>
      </pre>
    </div>
  );
}
