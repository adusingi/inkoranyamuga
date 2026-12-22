// The Worker configuration of one environment, as Wrangler itself reads it
// (`unstable_readConfig` of the pinned Wrangler applies the inheritance
// rules of environments). Used by scripts/preflight.sh and by
// tests/config/environments.test.mjs.
//
// CLI: node scripts/deploy/config.mjs <local|preview|production>
// prints one JSON object with the facts that preflight.sh checks. It never
// prints a secret: secrets are not in this file.
import { fileURLToPath } from "node:url";
import path from "node:path";
import { unstable_readConfig } from "wrangler";

const root = path.dirname(path.dirname(path.dirname(fileURLToPath(import.meta.url))));

/** The deploy environments; `local` is the top level (`wrangler dev`). */
export const ENVIRONMENTS = ["preview", "production"];

/** Variables that must never reach a deployed Worker. */
export const LOCAL_ONLY_VARS = ["APP_DEPLOYMENT", "MAILPIT_ENABLED", "MAILPIT_URL"];

/** The secrets that a deployed Worker needs (docs/RUNBOOK-ACCOUNTS.md). */
export const SECRETS = ["AUTH_MASTER_KEY", "ZEPTOMAIL_SEND_MAIL_TOKEN", "CONTACT_EMAIL"];

/** The resolved configuration of `env` (`local` or undefined: the top
 * level). WRANGLER_CONFIG names another file (tests of preflight.sh). */
export function read(env) {
  const config = unstable_readConfig({
    config: process.env.WRANGLER_CONFIG || path.join(root, "wrangler.jsonc"),
    env: env === "local" ? undefined : env,
  });
  return config;
}

/** A D1 id as Cloudflare gives it: a UUID. */
export function isRealD1Id(id) {
  return typeof id === "string" && /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/.test(id);
}

/** The facts of one environment for preflight.sh. */
export function facts(env) {
  const config = read(env);
  const db = (config.d1_databases ?? []).find((d) => d.binding === "DB") ?? {};
  return {
    name: config.name,
    database_name: db.database_name ?? "",
    database_id: db.database_id ?? "",
    database_id_real: isRealD1Id(db.database_id),
    migrations_dir: path.join(root, db.migrations_dir ?? "migrations"),
    public_origin: config.vars?.PUBLIC_ORIGIN ?? "",
    local_only_vars: LOCAL_ONLY_VARS.filter((name) => name in (config.vars ?? {})),
    local_only_names: LOCAL_ONLY_VARS,
    secrets: SECRETS,
  };
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const env = process.argv[2];
  if (!["local", ...ENVIRONMENTS].includes(env)) {
    console.error("usage: node scripts/deploy/config.mjs <local|preview|production>");
    process.exit(2);
  }
  console.log(JSON.stringify(facts(env)));
}
