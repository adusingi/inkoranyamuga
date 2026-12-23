// Measures the CPU time of single requests to a running `wrangler dev`,
// with the V8 CPU profiler of its devtools inspector (the one that
// `wrangler dev` opens itself, by default on port 9229).
//
// For each URL: start the profiler, send the request, wait for the answer,
// stop the profiler, and add the sampled time that is not "(idle)". Run it
// against a NEW `wrangler dev` (a new isolate), so that the first URL is
// the first load of the dictionary.
//
// Usage: node scripts/cpu-profile.mjs <inspector ws url> <url>...
// A <url> of the form `URL|FILE` is a POST of the JSON in FILE.
// With CPU_PROFILE_OUT=<file>, the profile of the first URL is written
// there (open it in the devtools, or sum it with scripts/profile-top.mjs).
// CPU_PROFILE_AT=<n> writes the profile of the URL at index n instead, for
// example the first call of a route after another request loaded the
// dictionary.
import { readFileSync, writeFileSync } from "node:fs";

const [ws, ...urls] = process.argv.slice(2);
if (!ws || urls.length === 0) {
  console.error("usage: node scripts/cpu-profile.mjs ws://127.0.0.1:9229/ws <url>...");
  process.exit(2);
}

// The inspector proxy of wrangler accepts only a local Origin.
const socket = new WebSocket(ws, { headers: { Origin: "http://localhost" } });
await new Promise((resolve, reject) => {
  socket.onopen = resolve;
  socket.onerror = reject;
});
let next = 1;
const waiting = new Map();
socket.onmessage = (event) => {
  const message = JSON.parse(event.data);
  const done = waiting.get(message.id);
  if (done) {
    waiting.delete(message.id);
    done(message);
  }
};
function send(method, params = {}) {
  const id = next++;
  socket.send(JSON.stringify({ id, method, params }));
  return new Promise((resolve) => waiting.set(id, resolve));
}

/** The sample step of the last profile with enough samples, in ms. */
let knownStep = null;

/**
 * Busy time from the samples: each sample that is not "(idle)" counts as
 * the median gap between samples. A long gap (the sampler did not run) is
 * not counted as busy time. A short request has only a few samples, often
 * with long idle gaps, so its median gap is not the step: it uses the step
 * of the last profile with at least 20 gaps.
 */
function cpu(profile) {
  const name = new Map(profile.nodes.map((n) => [n.id, n.callFrame.functionName]));
  const gaps = profile.timeDeltas.slice(1).sort((a, b) => a - b);
  let step = (gaps[Math.floor(gaps.length / 2)] ?? 0) / 1000;
  if (gaps.length >= 20) knownStep = step;
  else step = knownStep ?? step;
  let busy = 0;
  let gc = 0;
  for (const id of profile.samples) {
    const fn = name.get(id);
    if (fn === "(idle)") continue;
    busy += 1;
    if (fn === "(garbage collector)") gc += 1;
  }
  return { busy: busy * step, gc: gc * step, samples: profile.samples.length, step };
}

await send("Profiler.enable");
await send("Profiler.setSamplingInterval", { interval: 50 });
const profiled = Number(process.env.CPU_PROFILE_AT ?? 0);
for (const [at, item] of urls.entries()) {
  const [url, file] = item.split("|");
  const init = file
    ? { method: "POST", headers: { "content-type": "application/json" }, body: readFileSync(file) }
    : {};
  await send("Profiler.start");
  const started = performance.now();
  const response = await fetch(url, init);
  const body = await response.text();
  const wall = performance.now() - started;
  // Let the last samples arrive before the profiler stops.
  await new Promise((resolve) => setTimeout(resolve, 50));
  const { result } = await send("Profiler.stop");
  const t = cpu(result.profile);
  if (process.env.CPU_PROFILE_OUT && at === profiled) {
    writeFileSync(process.env.CPU_PROFILE_OUT, JSON.stringify(result.profile));
  }
  console.log(
    `${response.status}\t${body.length} B\twall ${wall.toFixed(1)} ms\tCPU ${t.busy.toFixed(2)} ms` +
      ` (GC ${t.gc.toFixed(2)}; ${t.samples} samples of ${(t.step * 1000).toFixed(0)} µs)` +
      `\t${init.method ?? "GET"} ${new URL(url).pathname}${new URL(url).search}`,
  );
}
// The inspector proxy does not finish the close handshake; do not wait.
socket.close();
process.exit(0);
