// The parser of scripts/cpu-remote.mjs on a recorded sample in the form
// that `wrangler tail --format json` prints (JSON.stringify(event, null,
// 4), one object after the other). The sample is made up: no real URL,
// address, cookie or account. Run: npm run test:scripts
import { test } from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import { measurement, median, splitObjects, summarize } from "../../scripts/cpu_remote/parse.mjs";
import { REQUESTS } from "../../scripts/cpu-remote.mjs";

const sample = fs.readFileSync(new URL("./tail-sample.txt", import.meta.url), "utf8");

test("the stream splits into whole objects, also in any cut", () => {
  const whole = splitObjects(sample);
  assert.equal(whole.objects.length, 7);
  assert.equal(whole.rest, "");
  for (const cut of [1, 100, 777, 2000, sample.length - 3]) {
    const first = splitObjects(sample.slice(0, cut));
    const second = splitObjects(first.rest + sample.slice(cut));
    assert.deepEqual([...first.objects, ...second.objects], whole.objects, `cut at ${cut}`);
  }
});

test("only the probes of this run are read, with the path and never the query", () => {
  const found = splitObjects(sample).objects
    .map((text) => measurement(JSON.parse(text), "feedc0de01"))
    .filter(Boolean);
  assert.deepEqual(found.map((m) => m.probe), [0, 1, 2, 3]);
  assert.deepEqual(found[0], { probe: 0, path: "/api/v1/terms", cpuTime: 7.25, wallTime: 48, outcome: "ok" });
  assert.equal(found[3].outcome, "exceededCpu");
  const kept = JSON.stringify(found);
  for (const secret of ["made-up-query", "made-up-token", "made-up-cookie", "cookie", "?", "worker.example"]) {
    assert.ok(!kept.includes(secret), secret);
  }
});

test("the summary gives median, maximum and exceededCpu for each kind", () => {
  const records = [
    { name: "terms", first: true, cold: true, cpuTime: 7.25, outcome: "ok" },
    { name: "terms", first: false, cpuTime: 0.61, outcome: "ok" },
    { name: "terms", first: false, cpuTime: 0.83, outcome: "ok" },
    { name: "terms", first: false, cpuTime: 0.7, outcome: "ok" },
    { name: "page", first: true, cold: false, cpuTime: 11.5, outcome: "exceededCpu" },
    { name: "page", first: false, cpuTime: 12, outcome: "exceededCpu" },
    { name: "page", first: false, cpuTime: 1, outcome: "canceled" },
  ];
  assert.deepEqual(summarize(records), [
    { name: "page", kind: "first (isolate maybe warm)", count: 1, median: 11.5, max: 11.5, exceededCpu: 1, otherOutcomes: 0 },
    { name: "page", kind: "warm", count: 2, median: 6.5, max: 12, exceededCpu: 1, otherOutcomes: 1 },
    { name: "terms", kind: "first (new isolate)", count: 1, median: 7.25, max: 7.25, exceededCpu: 0, otherOutcomes: 0 },
    { name: "terms", kind: "warm", count: 3, median: 0.7, max: 0.83, exceededCpu: 0, otherOutcomes: 0 },
  ]);
  assert.equal(median([]), null);
});

test("no measured request carries a sign-in path or a token", () => {
  for (const [name, request] of Object.entries(REQUESTS)) {
    assert.ok(!/sign-in|token=|get-api-key|contact/.test(request.path), name);
  }
  assert.deepEqual(Object.keys(REQUESTS), ["search", "page", "terms", "translate", "mcp", "a2a", "doc"]);
});
