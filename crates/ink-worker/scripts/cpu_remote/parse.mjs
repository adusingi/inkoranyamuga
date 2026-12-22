// The parser of `wrangler tail --format json` for scripts/cpu-remote.mjs.
// Wrangler prints each event as JSON.stringify(event, null, 4), so the
// stream is a row of JSON objects over many lines. Only these fields
// leave this module: the probe number (a header that the script sets),
// the path without its query, cpuTime, wallTime and outcome. No URL
// query and no other header is ever kept.

/** The probe header that the script sends with each request. */
export const PROBE = "x-cpu-probe";

/**
 * Splits `text` into complete top-level JSON objects and the rest (an
 * object that is not complete yet). Text outside objects is skipped.
 */
export function splitObjects(text) {
  const objects = [];
  let depth = 0;
  let start = -1;
  let inString = false;
  let escaped = false;
  for (let i = 0; i < text.length; i += 1) {
    const c = text[i];
    if (inString) {
      if (escaped) escaped = false;
      else if (c === "\\") escaped = true;
      else if (c === '"') inString = false;
      continue;
    }
    if (c === '"' && depth > 0) inString = true;
    else if (c === "{") {
      if (depth === 0) start = i;
      depth += 1;
    } else if (c === "}" && depth > 0) {
      depth -= 1;
      if (depth === 0) {
        objects.push(text.slice(start, i + 1));
        start = -1;
      }
    }
  }
  return { objects, rest: start >= 0 ? text.slice(start) : "" };
}

/** The path of a URL, without query and fragment. */
function pathOf(url) {
  try {
    return new URL(url).pathname;
  } catch {
    return "";
  }
}

/**
 * One measurement of a tail event of a request of this script, or null
 * (another request, a cron event, an event without CPU time).
 */
export function measurement(event, run) {
  const request = event?.event?.request;
  if (!request || typeof event.cpuTime !== "number") return null;
  const headers = request.headers ?? {};
  const probe = Object.entries(headers).find(([name]) => name.toLowerCase() === PROBE)?.[1];
  const match = typeof probe === "string" ? /^([a-z0-9]+)-(\d+)$/.exec(probe) : null;
  if (!match || match[1] !== run) return null;
  return {
    probe: Number(match[2]),
    path: pathOf(request.url),
    cpuTime: event.cpuTime,
    wallTime: typeof event.wallTime === "number" ? event.wallTime : null,
    outcome: String(event.outcome ?? "unknown"),
  };
}

/** Median of numbers (null for none). */
export function median(values) {
  if (values.length === 0) return null;
  const sorted = [...values].sort((a, b) => a - b);
  const mid = Math.floor(sorted.length / 2);
  return sorted.length % 2 ? sorted[mid] : (sorted[mid - 1] + sorted[mid]) / 2;
}

/**
 * The summary of records `{name, first, cold, cpuTime, outcome}`: for each
 * name, the first requests that were most likely cold and the warm ones,
 * with count, median and maximum CPU time, and the `exceededCpu` count.
 */
export function summarize(records) {
  const rows = [];
  const names = [...new Set(records.map((r) => r.name))].sort();
  for (const name of names) {
    for (const [kind, pick] of [
      ["first (new isolate)", (r) => r.first && r.cold],
      ["first (isolate maybe warm)", (r) => r.first && !r.cold],
      ["warm", (r) => !r.first],
    ]) {
      const chosen = records.filter((r) => r.name === name && pick(r));
      if (chosen.length === 0) continue;
      const cpu = chosen.map((r) => r.cpuTime);
      rows.push({
        name,
        kind,
        count: chosen.length,
        median: median(cpu),
        max: Math.max(...cpu),
        exceededCpu: chosen.filter((r) => r.outcome === "exceededCpu").length,
        otherOutcomes: chosen.filter((r) => !["ok", "exceededCpu"].includes(r.outcome)).length,
      });
    }
  }
  return rows;
}
