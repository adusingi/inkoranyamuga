"""The report of scripts/compare.py as an OKF v0.3 Markdown file: counts,
each real difference with its request, the accepted ones by rule, and
response times. It never holds a key: requests carry keys only in a
header, and the report names only paths."""

import datetime
import statistics
import urllib.parse

from compare_lib.rules import RULES

TOKYO = datetime.timezone(datetime.timedelta(hours=9))


def site(origin):
    """The host of an origin; the account name of a workers.dev address is
    hidden, because it is not for the repository."""
    host = urllib.parse.urlsplit(origin).netloc
    parts = host.split(".")
    if host.endswith(".workers.dev") and len(parts) == 4:
        return f"{parts[0]}.<account>.workers.dev"
    return host


def _times(values):
    if not values:
        return "–"
    values = sorted(values)
    p90 = values[min(len(values) - 1, int(len(values) * 0.9))]
    return f"{statistics.median(values):.0f} / {p90:.0f} / {values[-1]:.0f}"


def _cell(text):
    return str(text).replace("|", "\\|").replace("\n", " ")


def render(meta, records, flood, stopped):
    """The report text. ``records``: one dict per compared request;
    ``flood``: the 429 phase or None; ``stopped``: the reason of a stop or
    None."""
    now = datetime.datetime.now(TOKYO).isoformat(timespec="seconds")
    old, new = site(meta["old"]), site(meta["new"])
    count = {"equal": 0, "accepted": 0, "different": 0}
    by_rule = {}
    for r in records:
        count[r["verdict"]] += 1
        if r["rule"]:
            by_rule.setdefault(r["rule"], []).append(r)
    different = [r for r in records if r["verdict"] == "different"]
    state = "stopped" if stopped else ("complete" if len(records) == meta["planned"] else "partial")
    lines = [
        "---",
        "type: Report",
        f'title: "Comparison of the legacy routes: {old} and {new}"',
        f"description: Every legacy route of {old} (old) and {new} (new): status, content type and body of "
        f"{len(records)} of {meta['planned']} planned requests; {count['different']} real differences.",
        f'generated: {{ by: "ink-worker/compare.py", at: "{now}" }}',
        "---",
        "",
        f"# Comparison of the legacy routes: {old} and {new}",
        "",
        f"Run: {state}. Requests compared: {len(records)} of {meta['planned']}.",
    ]
    if stopped:
        lines += ["", f"**Stopped:** {stopped}"]
    lines += [
        "",
        "| Result | Count |",
        "| --- | --- |",
        f"| Equal | {count['equal']} |",
        f"| Accepted difference | {count['accepted']} |",
        f"| **Real difference** | **{count['different']}** |",
        "",
        "## Real differences",
        "",
    ]
    if different:
        lines += ["| Request | Key | Old | New | Where |", "| --- | --- | --- | --- | --- |"]
        for r in different:
            lines.append(f"| `{_cell(r['path'])}` | {r['auth']} | {r['old_status']} | {r['new_status']} "
                         f"| {_cell(r['detail'])} |")
    else:
        lines.append("None.")
    lines += ["", "## Accepted differences", ""]
    for rule, text in RULES.items():
        found = by_rule.get(rule, [])
        lines.append(f"- **{rule}** ({text}): {len(found)}"
                     + (": " + ", ".join(f"`{_cell(r['path'])}`" for r in found[:12]) if found else "")
                     + (", …" if len(found) > 12 else ""))
    if flood:
        limit = flood.get("limit", 40)

        def count(n, first):
            if not n:
                return f"no 429 in {limit} requests"
            return f"429 after {n} requests" if first else f"after {n}"
        lines += ["", "## 429 (`--with-429`)", "",
                  "One kept connection for each site, without a pause"
                  + (f" (connections opened: old {flood['old_connections']}, new {flood['new_connections']})"
                     if "old_connections" in flood else "") + ".", "",
                  f"- Old: {count(flood['old_count'], True)}; new: {count(flood['new_count'], False)}.",
                  f"- Bodies of the first 429: {flood['verdict']}.",
                  f"- Retry-After: old {flood['old_retry'] or 'none'}, new {flood['new_retry'] or 'none'}; "
                  "it and the count are accepted (A3)."]
    lines += ["", "## Response times", "",
              "Median / 90th percentile / maximum, in ms, measured by this script.", "",
              "| Kind | Old | New |", "| --- | --- | --- |"]
    kinds = sorted({r["kind"] for r in records})
    for kind in kinds + ["all"]:
        chosen = [r for r in records if kind in ("all", r["kind"])]
        lines.append(f"| {kind} | {_times([r['old_ms'] for r in chosen])} | {_times([r['new_ms'] for r in chosen])} |")
    return "\n".join(lines) + "\n"
