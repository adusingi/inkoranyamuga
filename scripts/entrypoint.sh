#!/bin/sh
set -e

if [ -z "${DATABASE_URL:-}" ]; then
  export DATABASE_URL="$(node <<'EOF'
const user = process.env.POSTGRES_USER || "postgres";
const password = process.env.POSTGRES_PASSWORD || "postgres";
const host = process.env.POSTGRES_HOST || "db";
const port = process.env.POSTGRES_PORT || "5432";
const database = process.env.POSTGRES_DB || "inkoranyamuga";

process.stdout.write(
  `postgresql://${encodeURIComponent(user)}:${encodeURIComponent(password)}@${host}:${port}/${database}`
);
EOF
)"
fi

tsx /app/scripts/check-and-seed.ts

exec node server.js
