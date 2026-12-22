// The busy time of one V8 profile (a .cpuprofile of scripts/cpu.sh with
// CPU_PROFILE_DIR) by function: self time and the time with callees, in
// ms, the same sample count as scripts/cpu-profile.mjs.
//
// Usage: node scripts/profile-top.mjs <file.cpuprofile> [rows]
import { readFileSync } from "node:fs";

const [file, rows = "25"] = process.argv.slice(2);
if (!file) {
  console.error("usage: node scripts/profile-top.mjs <file.cpuprofile> [rows]");
  process.exit(2);
}
const profile = JSON.parse(readFileSync(file, "utf8"));
const gaps = profile.timeDeltas.slice(1).sort((a, b) => a - b);
const step = (gaps[Math.floor(gaps.length / 2)] ?? 0) / 1000;
const nodes = new Map(profile.nodes.map((n) => [n.id, n]));
const parent = new Map();
for (const n of profile.nodes) for (const c of n.children ?? []) parent.set(c, n.id);
const label = (n) => n.callFrame.functionName || `(anonymous ${n.callFrame.url}:${n.callFrame.lineNumber})`;

const self = new Map();
const total = new Map();
let busy = 0;
for (const id of profile.samples) {
  const node = nodes.get(id);
  if (label(node) === "(idle)") continue;
  busy += 1;
  self.set(label(node), (self.get(label(node)) ?? 0) + 1);
  // Count each function once per sample, even when it recurses.
  const seen = new Set();
  for (let at = id; at !== undefined; at = parent.get(at)) {
    const name = label(nodes.get(at));
    if (!seen.has(name)) total.set(name, (total.get(name) ?? 0) + 1);
    seen.add(name);
  }
}
const ms = (n) => (n * step).toFixed(2).padStart(6);
console.log(`busy ${ms(busy)} ms (${busy} samples of ${(step * 1000).toFixed(0)} µs)`);
console.log("\nself time");
for (const [name, n] of [...self].sort((a, b) => b[1] - a[1]).slice(0, Number(rows))) console.log(`${ms(n)}  ${name}`);
console.log("\nwith callees");
for (const [name, n] of [...total].sort((a, b) => b[1] - a[1]).slice(0, Number(rows))) console.log(`${ms(n)}  ${name}`);
