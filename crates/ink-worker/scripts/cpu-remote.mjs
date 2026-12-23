#!/usr/bin/env node
// CPU time of the deployed Worker, from `wrangler tail --format json`
// (its events carry `cpuTime`, `wallTime` and `outcome`). For each path it
// sends a few requests with a probe header, reads their events, and
// appends one record per request to a file; then it prints, for each
// path, the median and the maximum CPU time and the count of
// `exceededCpu` outcomes over all records of the file.
//
// The first request of a run can be the first one of a new isolate: run
// the script right after a deploy, with --first <name>
// (docs/RUNBOOK-CLOUDFLARE.md, "CPU time"). The record calls it "new
// isolate" only when its wall time is above the wall time of every warm
// request of the run (only a new isolate loads the dictionary from D1).
//
// No path has a sign-in token. The script never prints a URL query or a
// header, and the record file holds names and numbers only.
//
// Usage (from crates/ink-worker, logged in with `npx wrangler login`):
//   node scripts/cpu-remote.mjs <preview|production> <origin> [--first NAME] [--warm N]
//        [--wait SECONDS] [--record FILE] [--no-header-filter]
//   node scripts/cpu-remote.mjs --summary [--record FILE]
// Names: search, page, terms, translate, mcp, a2a, doc.
import { spawn } from "node:child_process";
import { randomBytes } from "node:crypto";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { measurement, splitObjects, summarize, PROBE } from "./cpu_remote/parse.mjs";

const crate = path.dirname(path.dirname(fileURLToPath(import.meta.url)));
const mcpCall = JSON.stringify({
  jsonrpc: "2.0", id: 1, method: "tools/call",
  params: { name: "search_terms", arguments: { q: "computer" } },
});
const a2aCall = JSON.stringify({
  jsonrpc: "2.0", id: 1, method: "SendMessage",
  params: { message: { messageId: "cpu", role: "ROLE_USER", parts: [{ data: { skill: "search_terms", input: { q: "computer" } } }] } },
});

/** The measured requests: no query holds a token. */
export const REQUESTS = {
  search: { path: "/api/internal/terms?q=computer" },
  page: { path: "/?q=computer" },
  terms: { path: "/api/v1/terms?q=computer" },
  translate: { path: "/api/v1/translate?term=computer" },
  mcp: {
    path: "/mcp", method: "POST", body: mcpCall,
    headers: { "content-type": "application/json", accept: "application/json, text/event-stream", "mcp-protocol-version": "2025-11-25" },
  },
  a2a: {
    path: "/a2a", method: "POST", body: a2aCall,
    headers: { "content-type": "application/json", "a2a-version": "1.0" },
  },
  doc: { path: "/api-docs/reference/get-term" },
};

function options(argv) {
  const out = { warm: 4, wait: 10, record: path.join(crate, ".wrangler", "cpu-remote", "records.jsonl") };
  const rest = [];
  for (let i = 0; i < argv.length; i += 1) {
    const arg = argv[i];
    if (arg === "--summary") out.summary = true;
    else if (arg === "--no-header-filter") out.noFilter = true;
    else if (["--first", "--warm", "--wait", "--record"].includes(arg)) out[arg.slice(2)] = argv[(i += 1)];
    else rest.push(arg);
  }
  [out.env, out.origin] = rest;
  out.warm = Number(out.warm);
  out.wait = Number(out.wait);
  return out;
}

function usage(text) {
  console.error(`${text}\nusage: node scripts/cpu-remote.mjs <preview|production> <origin> [--first NAME] [--warm N] [--wait S] [--record FILE]\n       node scripts/cpu-remote.mjs --summary [--record FILE]`);
  process.exit(2);
}

function printSummary(file) {
  const records = fs.existsSync(file)
    ? fs.readFileSync(file, "utf8").split("\n").filter(Boolean).map((line) => JSON.parse(line))
    : [];
  const ms = (v) => (v === null ? "–" : v.toFixed(2));
  console.log(`${records.length} records in ${file}`);
  console.log("name       kind                        count  median ms  max ms  exceededCpu  other");
  for (const row of summarize(records)) {
    console.log(`${row.name.padEnd(10)} ${row.kind.padEnd(27)} ${String(row.count).padStart(5)}  ${ms(row.median).padStart(9)}  ${ms(row.max).padStart(6)}  ${String(row.exceededCpu).padStart(11)}  ${String(row.otherOutcomes).padStart(5)}`);
  }
}

const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

async function main() {
  const opts = options(process.argv.slice(2));
  if (opts.summary) return printSummary(opts.record);
  if (!["preview", "production"].includes(opts.env)) usage("the first argument is preview or production");
  if (!/^https:\/\/[a-z0-9.-]+$/.test(opts.origin ?? "")) usage("the origin is https://host, without a path");
  if (opts.first && !REQUESTS[opts.first]) usage(`unknown name: ${opts.first}`);
  if (!(opts.warm >= 1 && opts.warm <= 4)) usage("--warm is 1 to 4 (the anonymous limit is 30 a minute)");
  const run = randomBytes(5).toString("hex");
  const plan = [];
  if (opts.first) plan.push({ name: opts.first, first: true });
  for (let round = 0; round < opts.warm; round += 1) {
    for (const name of Object.keys(REQUESTS)) plan.push({ name, first: false });
  }

  const wrangler = process.env.WRANGLER ?? "npx";
  const args = process.env.WRANGLER ? [] : ["wrangler"];
  // The header filter keeps other traffic out of the tail (less sampling);
  // --no-header-filter reads every event and still keeps only the probes.
  const filter = opts.noFilter ? [] : ["--header", PROBE];
  const tail = spawn(wrangler, [...args, "tail", "--env", opts.env, "--format", "json", ...filter],
    { cwd: crate, stdio: ["ignore", "pipe", "pipe"] });
  const seen = new Map();
  let buffer = "";
  let errors = "";
  tail.stdout.on("data", (chunk) => {
    const { objects, rest } = splitObjects(buffer + chunk.toString());
    buffer = rest;
    for (const text of objects) {
      let found = null;
      try { found = measurement(JSON.parse(text), run); } catch { /* not an event */ }
      if (found) seen.set(found.probe, found);
    }
  });
  tail.stderr.on("data", (chunk) => { errors = (errors + chunk.toString()).slice(-2000); });
  console.log(`run ${run}: waiting ${opts.wait} s for the tail to connect`);
  await sleep(opts.wait * 1000);
  if (tail.exitCode !== null) {
    console.error(`wrangler tail stopped:\n${errors}`);
    process.exit(1);
  }

  for (const [n, item] of plan.entries()) {
    const request = REQUESTS[item.name];
    const response = await fetch(opts.origin + request.path, {
      method: request.method ?? "GET",
      headers: { "user-agent": "cpu-probe/1.0", [PROBE]: `${run}-${n}`, ...(request.headers ?? {}) },
      body: request.body,
    });
    await response.arrayBuffer();
    item.status = response.status;
    await sleep(500);
  }
  const deadline = Date.now() + 60_000;
  while (seen.size < plan.length && Date.now() < deadline) await sleep(500);
  tail.kill("SIGINT");

  const warmWall = [...seen.entries()].filter(([n]) => !plan[n].first).map(([, m]) => m.wallTime ?? 0);
  const records = [];
  for (const [n, item] of plan.entries()) {
    const m = seen.get(n);
    if (!m) continue;
    const cold = item.first && m.wallTime !== null && m.wallTime > Math.max(0, ...warmWall);
    records.push({ run, name: item.name, first: item.first, cold, status: item.status,
      cpuTime: m.cpuTime, wallTime: m.wallTime, outcome: m.outcome });
  }
  fs.mkdirSync(path.dirname(opts.record), { recursive: true });
  fs.appendFileSync(opts.record, records.map((r) => JSON.stringify(r) + "\n").join(""));
  const statuses = [...new Set(plan.map((p) => p.status))].join(", ");
  console.log(`${plan.length} requests (statuses ${statuses}); ${records.length} events read; ${plan.length - records.length} missing (tail sampling or a slow tail)`);
  const first = records.find((r) => r.first);
  if (first) console.log(`first request (${first.name}): ${first.cpuTime} ms CPU, ${first.cold ? "most likely a new isolate" : "the isolate was maybe warm"}`);
  printSummary(opts.record);
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  main().catch((error) => {
    console.error(`cpu-remote failed: ${error.name}`);
    process.exit(1);
  });
}
