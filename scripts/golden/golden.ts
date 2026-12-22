// Writes crates/ink-core/tests/golden/search.json: the results of the
// PostgreSQL search for many cases, for `cargo test` without Docker.
//
// It runs every case twice:
//   1. With the SQL of src/lib/search.ts plus `e.id` as the last sort key, so
//      that equal headwords come in a fixed order. This goes in the file.
//   2. With search() of src/lib/search.ts itself. The totals, headwords and
//      scores must be the same as in 1; only rows with an equal headword
//      and score may change places.
// Run it through scripts/golden/run.sh, which starts and seeds the server.
import { readFileSync, writeFileSync } from "fs";
import { resolve } from "path";
import postgres from "postgres";
import { search, type SearchOptions } from "../../src/lib/search";
import { optionCases, queryCases, type Case, type RawEntry } from "./cases";

const OUT = resolve(process.cwd(), "crates/ink-core/tests/golden/search.json");
const MIN_SIMILARITY = 0.05;
const sql = postgres(process.env.DATABASE_URL ?? "");

type Row = { id: number; headword_kin: string; score: number | null };

// The SQL of search.ts, with the same parameters, plus `e.id` in ORDER BY.
async function golden(query: string, options: SearchOptions) {
  const page = Math.max(1, options.page ?? 1);
  const limit = Math.min(100, Math.max(1, options.limit ?? 20));
  const offset = (page - 1) * limit;
  const domain = options.domain?.trim() || null;
  const q = query.trim();
  const letterRaw = (options.letter ?? "").trim().toUpperCase();
  const letter = letterRaw.length === 1 && letterRaw >= "A" && letterRaw <= "Z" ? letterRaw : null;

  const byDomain = domain ? sql`AND d.name = ${domain}` : sql``;
  let where;
  let score = sql`NULL::float8`;
  let order = sql`e.headword_kin, e.id`;
  if (letter && !q) {
    where = sql`e.headword_kin ILIKE ${letter + "%"} ${byDomain}`;
  } else if (!q) {
    where = sql`TRUE ${byDomain}`;
  } else {
    where = sql`(
      similarity(e.headword_kin, ${q}) > ${MIN_SIMILARITY}
      OR similarity(e.english_text, ${q}) > ${MIN_SIMILARITY}
      OR similarity(e.french_text, ${q}) > ${MIN_SIMILARITY}
    ) ${byDomain}`;
    score = sql`(
      similarity(e.headword_kin, ${q}) * 2 +
      similarity(e.english_text, ${q}) +
      similarity(e.french_text, ${q})
    ) / 4`;
    order = sql`score DESC, e.headword_kin, e.id`;
  }
  const rows = await sql<Row[]>`
    SELECT e.id, e.headword_kin, ${score} AS score
    FROM entries e LEFT JOIN domains d ON d.id = e.domain_id
    WHERE ${where}
    ORDER BY ${order}
    LIMIT ${limit} OFFSET ${offset}
  `;
  const [{ total }] = await sql<{ total: number }[]>`
    SELECT count(*)::int AS total
    FROM entries e LEFT JOIN domains d ON d.id = e.domain_id
    WHERE ${where}
  `;
  return { rows, total, page, limit };
}

// Compares golden() with search(); returns the number of tie swaps.
async function crossCheck(c: Case, g: Awaited<ReturnType<typeof golden>>) {
  const r = await search(c.q, c.options);
  const data = r.data as unknown as Row[];
  const where = JSON.stringify(c);
  if (r.total !== g.total || r.page !== g.page || r.limit !== g.limit) {
    throw new Error(`totals differ for ${where}`);
  }
  if (data.length !== g.rows.length) throw new Error(`page sizes differ for ${where}`);
  let swaps = 0;
  data.forEach((row, i) => {
    const want = g.rows[i];
    if (row.headword_kin !== want.headword_kin || (row.score ?? null) !== want.score) {
      throw new Error(`row ${i} differs for ${where}`);
    }
    if (row.id !== want.id) swaps++;
  });
  return swaps;
}

async function main() {
  const raw: RawEntry[] = JSON.parse(readFileSync("data/dictionary.json", "utf-8"));
  const [{ version }] = await sql`SELECT version()`;
  const domains = await sql<{ id: number; name: string }[]>`SELECT id, name FROM domains ORDER BY id`;
  const entries = await sql<{ id: number; entry_id: string; domain_id: number }[]>`
    SELECT id, entry_id, domain_id FROM entries ORDER BY id`;

  // Headword order of the database collation, and proof that it is the
  // code point order (COLLATE "C" compares bytes; UTF-8 keeps the order).
  const order = await sql<{ id: number }[]>`SELECT id FROM entries ORDER BY headword_kin, id`;
  const bytes = await sql<{ id: number }[]>`
    SELECT id FROM entries ORDER BY headword_kin COLLATE "C", id`;
  if (order.some((r, i) => r.id !== bytes[i].id)) {
    throw new Error("headword order of en_US.utf8 is not the code point order");
  }

  const cases = [...queryCases(raw), ...optionCases(domains.map((d) => d.name))];
  const lines: string[] = [];
  let swaps = 0;
  for (const c of cases) {
    const g = await golden(c.q, c.options);
    swaps += await crossCheck(c, g);
    lines.push(
      JSON.stringify({
        q: c.q,
        ...c.options,
        total: g.total,
        page_used: g.page,
        limit_used: g.limit,
        ids: g.rows.map((r) => r.id),
        scores: g.rows.every((r) => r.score === null) ? null : g.rows.map((r) => r.score),
      })
    );
  }

  // Cases where a similarity is exactly the float4 1/20, the filter's edge.
  const [{ edge }] = await sql<{ edge: number }[]>`
    SELECT count(*)::int AS edge FROM unnest(${cases.map((c) => c.q.trim())}::text[]) AS q
    WHERE q <> '' AND EXISTS (SELECT 1 FROM entries e WHERE
      similarity(e.headword_kin, q) = 0.05::real OR similarity(e.english_text, q) = 0.05::real
      OR similarity(e.french_text, q) = 0.05::real)`;
  if (edge === 0) throw new Error("no case has a similarity of exactly 0.05");

  const text = `{
"server": ${JSON.stringify(version)},
"domains": ${JSON.stringify(domains.map((d) => [d.id, d.name]))},
"entries": ${JSON.stringify(entries.map((e) => [e.id, e.entry_id, e.domain_id]))},
"headword_order": ${JSON.stringify(order.map((r) => r.id))},
"cases": [
${lines.join(",\n")}
]
}
`;
  writeFileSync(OUT, text);
  console.log(
    `Wrote ${OUT}: ${cases.length} cases, ${edge} with a similarity of exactly 0.05, ` +
      `${swaps} rows where search.ts orders equal headwords differently`
  );
}

main()
  .then(() => process.exit(0))
  .catch((err) => {
    console.error(err);
    process.exit(1);
  });
