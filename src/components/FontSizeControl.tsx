"use client";

import { useEffect, useState } from "react";

const STORAGE_KEY = "font-size-level";
const LEVELS = ["normal", "large", "larger"] as const;
type FontSizeLevel = (typeof LEVELS)[number];

const LABELS: Record<FontSizeLevel, string> = {
  normal: "A",
  large: "A+",
  larger: "A++",
};

function readStoredLevel(): FontSizeLevel {
  if (typeof window === "undefined") return "normal";
  const stored = window.localStorage.getItem(STORAGE_KEY);
  if (stored === "large" || stored === "larger") return stored;
  return "normal";
}

function readAppliedLevel(): FontSizeLevel {
  if (typeof document === "undefined") return "normal";
  const level = document.documentElement.getAttribute("data-font-size");
  if (level === "large" || level === "larger") return level;
  return "normal";
}

function applyLevel(level: FontSizeLevel) {
  if (level === "normal") {
    document.documentElement.removeAttribute("data-font-size");
  } else {
    document.documentElement.setAttribute("data-font-size", level);
  }
  window.localStorage.setItem(STORAGE_KEY, level);
}

export function FontSizeControl() {
  const [level, setLevel] = useState<FontSizeLevel>("normal");

  useEffect(() => {
    const timeout = setTimeout(() => {
      const appliedLevel = readAppliedLevel();
      const storedLevel = readStoredLevel();
      setLevel(appliedLevel === storedLevel ? appliedLevel : storedLevel);
    }, 0);

    return () => clearTimeout(timeout);
  }, []);

  function choose(next: FontSizeLevel) {
    setLevel(next);
    applyLevel(next);
  }

  return (
    <div role="group" aria-label="Text size" className="flex items-center gap-1">
      {LEVELS.map((l) => {
        const active = level === l;
        return (
          <button
            key={l}
            type="button"
            onClick={() => choose(l)}
            aria-pressed={active}
            aria-label={`Set text size to ${l}`}
            className="font-size-btn"
            data-active={active}
          >
            {LABELS[l]}
          </button>
        );
      })}
    </div>
  );
}
