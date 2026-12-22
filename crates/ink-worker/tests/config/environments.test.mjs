// The deploy environments of wrangler.jsonc, as the pinned Wrangler reads
// them. Wrangler does not inherit bindings and variables into an
// environment, so each one must repeat every binding, limit and variable
// of the top level (the local Worker). Run: npm run test:config
import { test } from "node:test";
import assert from "node:assert/strict";
import { read, ENVIRONMENTS, LOCAL_ONLY_VARS, isRealD1Id } from "../../scripts/deploy/config.mjs";

const local = read("local");

// Every key of the configuration that holds bindings (Wrangler
// configuration, "Non-inheritable keys" and "Bindings").
const BINDING_KEYS = [
  "d1_databases", "ratelimits", "kv_namespaces", "r2_buckets", "services", "queues",
  "vectorize", "hyperdrive", "analytics_engine_datasets", "send_email", "workflows",
  "dispatch_namespaces", "mtls_certificates", "secrets_store_secrets", "browser", "ai",
  "images", "version_metadata", "durable_objects", "tail_consumers",
];

/** The binding names of one key, whatever its shape. */
function names(value) {
  if (value === undefined || value === null) return [];
  if (Array.isArray(value)) return value.map((b) => b.binding ?? b.name ?? JSON.stringify(b)).sort();
  if (Array.isArray(value.bindings)) return names(value.bindings);
  if (Array.isArray(value.producers) || Array.isArray(value.consumers)) {
    return [...names(value.producers ?? []), ...names(value.consumers ?? [])];
  }
  return [value.binding ?? JSON.stringify(value)];
}

for (const env of ENVIRONMENTS) {
  const worker = read(env);

  test(`${env}: every binding of the local Worker is there`, () => {
    for (const key of BINDING_KEYS) {
      assert.deepEqual(names(worker[key]), names(local[key]), `${env}: ${key}`);
    }
  });

  test(`${env}: every rate limit has the limit and period of the local one`, () => {
    for (const binding of local.ratelimits) {
      const own = worker.ratelimits.find((b) => b.name === binding.name);
      assert.ok(own, `${env}: ${binding.name}`);
      assert.deepEqual(own.simple, binding.simple, `${env}: ${binding.name}`);
    }
  });

  test(`${env}: every variable of the local Worker has the same value`, () => {
    for (const [name, value] of Object.entries(local.vars)) {
      assert.equal(worker.vars[name], value, `${env}: ${name}`);
    }
  });

  test(`${env}: D1 has its own name, the migrations, and a placeholder or a real id`, () => {
    const [db] = worker.d1_databases;
    assert.equal(db.binding, "DB");
    assert.equal(db.migrations_dir, local.d1_databases[0].migrations_dir);
    assert.notEqual(db.database_name, local.d1_databases[0].database_name);
    assert.ok(isRealD1Id(db.database_id) || /^REPLACE-WITH-/.test(db.database_id), db.database_id);
  });

  test(`${env}: the cron, logs off and the static files`, () => {
    assert.deepEqual(worker.triggers, local.triggers);
    assert.equal(worker.observability?.enabled, false);
    assert.deepEqual(worker.assets, local.assets);
    assert.equal(worker.main, local.main);
  });

  test(`${env}: no local-only variable`, () => {
    for (const name of LOCAL_ONLY_VARS) assert.ok(!(name in worker.vars), `${env}: ${name}`);
  });
}

test("the three Workers have their own names and databases", () => {
  const [preview, production] = ENVIRONMENTS.map(read);
  assert.equal(preview.name, "inkoranyamuga-preview");
  assert.equal(production.name, "inkoranyamuga");
  assert.notEqual(local.name, production.name);
  assert.notEqual(local.name, preview.name);
  const names = [local, preview, production].map((c) => c.d1_databases[0].database_name);
  assert.equal(new Set(names).size, 3);
  const ids = [local, preview, production].map((c) => c.d1_databases[0].database_id);
  assert.equal(new Set(ids).size, 3);
});

test("preview counts in its own rate-limit namespaces", () => {
  const preview = read("preview");
  const production = read("production");
  const ids = (c) => c.ratelimits.map((b) => Number(b.namespace_id)).sort();
  assert.deepEqual(ids(preview), [2131, 2132, 2133, 2134, 2135, 2136, 2137]);
  assert.deepEqual(ids(production), [2031, 2032, 2033, 2034, 2035, 2036, 2037]);
  for (const binding of local.ratelimits) {
    const p = preview.ratelimits.find((b) => b.name === binding.name);
    assert.equal(Number(p.namespace_id), Number(binding.namespace_id) + 100, binding.name);
  }
});

test("preview: workers.dev on, preview URLs off, noindex, origin given at the deploy", () => {
  const preview = read("preview");
  assert.equal(preview.workers_dev, true);
  assert.equal(preview.preview_urls, false);
  assert.equal(preview.vars.ROBOTS_NOINDEX, "true");
  assert.ok(!("PUBLIC_ORIGIN" in preview.vars), "the account subdomain is not for the repository");
  assert.deepEqual(preview.routes ?? [], []);
  assert.equal(preview.route, undefined);
});

test("production: no workers.dev, no preview URLs, one route on the public name, never noindex", () => {
  const production = read("production");
  assert.equal(production.workers_dev, false);
  assert.equal(production.preview_urls, false);
  const pattern = "inkoranyamuga.mobayilo.com/*";
  assert.deepEqual(production.routes, [{ pattern, zone_name: "mobayilo.com" }]);
  assert.equal(`https://${pattern}`, `${production.vars.PUBLIC_ORIGIN}/*`);
  assert.equal(production.route, undefined);
  assert.equal(production.vars.PUBLIC_ORIGIN, "https://inkoranyamuga.mobayilo.com");
  assert.ok(!("ROBOTS_NOINDEX" in production.vars));
});

test("a deploy without --env reaches no real Worker", () => {
  assert.equal(local.workers_dev, false);
  assert.equal(local.preview_urls, false);
  assert.ok(!isRealD1Id(local.d1_databases[0].database_id));
  assert.ok(!("ROBOTS_NOINDEX" in local.vars));
});
