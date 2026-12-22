#!/usr/bin/env bash
# Writes the golden files of crates/ink-core from a throwaway PostgreSQL:
#   crates/ink-core/tests/golden/search.json  (golden.ts)
#   crates/ink-core/src/pg_ctype_tables.rs    (ctype.ts)
# The server is postgres:16-alpine, as in production, set up with
# scripts/db-init.sql and seeded with scripts/seed.ts. Needs Docker and
# `pnpm install`. The container is removed at the end.
#
# Usage: scripts/golden/run.sh   (GOLDEN_PG_PORT, default 55436)
set -euo pipefail

cd "$(dirname "$0")/../.."
port="${GOLDEN_PG_PORT:-55436}"
name="ink-golden"

docker run -d --rm --name "$name" -p "127.0.0.1:${port}:5432" \
  -e POSTGRES_PASSWORD=postgres -e POSTGRES_DB=inkoranyamuga \
  -v "$PWD/scripts/db-init.sql:/docker-entrypoint-initdb.d/init.sql:ro" \
  postgres:16-alpine >/dev/null
trap 'docker rm -f "$name" >/dev/null' EXIT

# The init scripts run on a socket-only server; TCP opens after them.
for _ in $(seq 1 60); do
  if docker exec "$name" pg_isready -q -h 127.0.0.1 -U postgres -d inkoranyamuga; then
    break
  fi
  sleep 1
done

export DATABASE_URL="postgresql://postgres:postgres@127.0.0.1:${port}/inkoranyamuga"
pnpm -s tsx scripts/seed.ts
pnpm -s tsx scripts/golden/golden.ts
pnpm -s tsx scripts/golden/ctype.ts
