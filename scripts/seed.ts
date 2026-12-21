import { readFileSync } from "fs";
import { resolve } from "path";
import postgres from "postgres";

// Same rules as scripts/entrypoint.sh, so `docker exec … tsx scripts/seed.ts`
// works in the production container, where only POSTGRES_* parts are set.
function databaseUrl(): string {
  if (process.env.DATABASE_URL) return process.env.DATABASE_URL;
  if (!process.env.POSTGRES_HOST && !process.env.POSTGRES_PASSWORD) {
    return "postgresql://postgres:postgres@localhost:5436/inkoranyamuga";
  }
  const user = encodeURIComponent(process.env.POSTGRES_USER || "postgres");
  const password = encodeURIComponent(process.env.POSTGRES_PASSWORD || "postgres");
  const host = process.env.POSTGRES_HOST || "db";
  const port = process.env.POSTGRES_PORT || "5432";
  const database = process.env.POSTGRES_DB || "inkoranyamuga";
  return `postgresql://${user}:${password}@${host}:${port}/${database}`;
}

const DATABASE_URL = databaseUrl();

function normalizeQuotes(s: string): string {
  // Normalize all single-quote variants (curly, straight, low-9) to ASCII apostrophe
  return s.replace(/[‘’‚‛`´]/g, "’");
}

// Normalize the 40 raw domain strings from the source PDF parse into clean canonical names
// Keys use straight apostrophes; normalizeQuotes is applied to raw domains before lookup
const RAW_DOMAIN_MAP: Record<string, string> = {
  "Ibikoresho bya mudasobwa.": "Ibikoresho bya mudasobwa",
  "Ibikoresho by’itangazamakuru.": "Ibikoresho by’itangazamakuru",
  // Computer technology variants (typos + case + trailing punctuation)
  "Ikorabuhanga rya mudasobwa.": "Ikoranabuhanga rya mudasobwa",
  "Ikoranabuhaga rya mudasobwa.": "Ikoranabuhanga rya mudasobwa",
  "Ikoranabuhanaga rya mudasobwa.": "Ikoranabuhanga rya mudasobwa",
  "Ikoranabuhanga koranabuhanga.": "Ikoranabuhanga rya mudasobwa",
  "Ikoranabuhanga rya mudasobwa": "Ikoranabuhanga rya mudasobwa",
  "Ikoranabuhanga rya mudasobwa.": "Ikoranabuhanga rya mudasobwa",
  "Ikoranabuhanga rya mudasobwa. (Biotechnology, imaging ikoreshwa kwa mugaganga).":
    "Ikoranabuhanga rya mudasobwa",
  "Ikoranabuhanga wa mudasobwa.": "Ikoranabuhanga rya mudasobwa",
  "Ikorananabuhanga rya mudasobwa.": "Ikoranabuhanga rya mudasobwa",
  "Inkoranabuhanga rya mudasobwa.": "Ikoranabuhanga rya mudasobwa",
  // Internet/web technology
  "Ikoranabuhanga rya Murandasi.": "Ikoranabuhanga rya murandasi",
  "Ikoranabuhanga rya murandasi.": "Ikoranabuhanga rya murandasi",
  "koranabuhanga rya murandasi.": "Ikoranabuhanga rya murandasi",
  // Domain-specific
  "Ikoranabuhanga ndangamuntu": "Ikoranabuhanga ndangamuntu",
  "Ikoranabuhanga ndangamuntu.": "Ikoranabuhanga ndangamuntu",
  "Ikoranabuhanga ngaragazabimenyetso.": "Ikoranabuhanga ngaragazabimenyetso",
  "Ikoranabuhanga rya ngaragazabimenyetso.":
    "Ikoranabuhanga ngaragazabimenyetso",
  "Ikoranabuhanga ry’imari.": "Ikoranabuhanga ry’imari",
  "Ikoranabuhanga y’imari.": "Ikoranabuhanga ry’imari",
  "Ikoranabuhanga ry’amajwi": "Ikoranabuhanga ry’amajwi",
  "Ikoranabuhanga ry’amajwi.": "Ikoranabuhanga ry’amajwi",
  "Ikoranabuhanga ry’amashusho": "Ikoranabuhanga ry’amashusho",
  "Ikoranabuhanga ry’amashusho.": "Ikoranabuhanga ry’amashusho",
  "Ikoranabuhanga ry’imiraba.": "Ikoranabuhanga ry’imiraba",
  "Ikoranabuhanga ry’itumanaho.": "Ikoranabuhanga ry’itumanaho",
  "Imbonezanzira koranabuhanga.": "Imbonezanzira koranabuhanga",
  "Isakazabumenyi koranabuhanga.": "Isakazabumenyi koranabuhanga",
  "Isakazamakuru.": "Isakazamakuru",
  "Itangazabumenyi koranabuhanga.": "Itangazabumenyi koranabuhanga",
  "Itumanaho koranabuhanga.": "Itumanaho koranabuhanga",
  "Ubwenge buhangano": "Ubwenge buhangano",
  "Ubwenge buhangano.": "Ubwenge buhangano",
  "Ubwenge bukorano.": "Ubwenge bukorano",
  "Urusobe Ntangazamakuru.": "Urusobe ntangazamakuru",
  "Urusobe ntagamakuru.": "Urusobe ntangazamakuru",
  "Urusobe ntangamakuru.": "Urusobe ntangazamakuru",
  "Urusobe ntangazamakuru.": "Urusobe ntangazamakuru",
};

// Build a normalized lookup map so key comparisons always use straight apostrophes
const DOMAIN_MAP = Object.fromEntries(
  Object.entries(RAW_DOMAIN_MAP).map(([k, v]) => [normalizeQuotes(k), v])
);

interface RawEntry {
  entry_id: string;
  headword_kin: string;
  pronunciation_kin: string;
  synonym_kin: string;
  english_terms: string[];
  french_terms: string[];
  domain: string;
  definition_kin: string;
  source_page: number;
  source_year: number;
}

async function seed() {
  const client = postgres(DATABASE_URL);

  console.log("Enabling pg_trgm extension...");
  await client`CREATE EXTENSION IF NOT EXISTS pg_trgm`;

  console.log("Creating tables...");
  await client`
    CREATE TABLE IF NOT EXISTS domains (
      id   SERIAL PRIMARY KEY,
      name TEXT UNIQUE NOT NULL
    )
  `;
  await client`
    CREATE TABLE IF NOT EXISTS entries (
      id             SERIAL PRIMARY KEY,
      entry_id       TEXT UNIQUE NOT NULL,
      headword_kin   TEXT NOT NULL,
      pronunciation  TEXT,
      synonym_kin    TEXT,
      english_terms  TEXT[] NOT NULL DEFAULT '{}',
      french_terms   TEXT[] NOT NULL DEFAULT '{}',
      -- Stored text columns for pg_trgm indexing (arrays can't be indexed directly)
      english_text   TEXT NOT NULL DEFAULT '',
      french_text    TEXT NOT NULL DEFAULT '',
      domain_id      INTEGER REFERENCES domains(id),
      definition_kin TEXT NOT NULL,
      source_page    INTEGER,
      source_year    INTEGER
    )
  `;

  console.log("Creating GIN indexes for pg_trgm search...");
  await client`
    CREATE INDEX IF NOT EXISTS idx_entries_headword_trgm
    ON entries USING GIN (headword_kin gin_trgm_ops)
  `;
  await client`
    CREATE INDEX IF NOT EXISTS idx_entries_english_trgm
    ON entries USING GIN (english_text gin_trgm_ops)
  `;
  await client`
    CREATE INDEX IF NOT EXISTS idx_entries_french_trgm
    ON entries USING GIN (french_text gin_trgm_ops)
  `;

  const dataPath = resolve(
    process.cwd(),
    process.env.DICTIONARY_PATH ?? "data/dictionary.json"
  );
  console.log(`Loading dictionary from ${dataPath}...`);
  const raw: RawEntry[] = JSON.parse(readFileSync(dataPath, "utf-8"));

  // Collect unique normalized domain names
  const uniqueDomains = [
    ...new Set(
      raw.map((e) => {
        const rawDomain = normalizeQuotes(e.domain);
        return DOMAIN_MAP[rawDomain] ?? rawDomain.replace(/\.$/, "").trim();
      })
    ),
  ].sort();

  console.log(`Inserting ${uniqueDomains.length} domains...`);
  for (const name of uniqueDomains) {
    await client`
      INSERT INTO domains (name) VALUES (${name})
      ON CONFLICT (name) DO NOTHING
    `;
  }

  // Build domain name → id index
  const domainRows = await client`SELECT id, name FROM domains`;
  const domainIndex = new Map(domainRows.map((r) => [r.name as string, r.id as number]));

  console.log(`Inserting ${raw.length} entries...`);
  let inserted = 0;
  let skipped = 0;

  for (const e of raw) {
    const rawDomain = normalizeQuotes(e.domain);
    const normalizedDomain =
      DOMAIN_MAP[rawDomain] ?? rawDomain.replace(/\.$/, "").trim();
    const domainId = domainIndex.get(normalizedDomain) ?? null;

    const englishText = e.english_terms.join(" ");
    const frenchText = e.french_terms.join(" ");

    const result = await client`
      INSERT INTO entries (
        entry_id, headword_kin, pronunciation, synonym_kin,
        english_terms, french_terms, english_text, french_text,
        domain_id, definition_kin, source_page, source_year
      ) VALUES (
        ${e.entry_id},
        ${e.headword_kin},
        ${e.pronunciation_kin || null},
        ${e.synonym_kin || null},
        ${e.english_terms},
        ${e.french_terms},
        ${englishText},
        ${frenchText},
        ${domainId},
        ${e.definition_kin},
        ${e.source_page ?? null},
        ${e.source_year ?? null}
      )
      ON CONFLICT (entry_id) DO NOTHING
      RETURNING id
    `;
    if (result.length > 0) inserted++;
    else skipped++;
  }

  console.log(`Done. Inserted: ${inserted}, Skipped (already exist): ${skipped}`);

  const [{ count }] = await client`SELECT count(*)::int AS count FROM entries`;
  console.log(`Total entries in DB: ${count}`);

  await client.end();
}

seed().catch((err) => {
  console.error(err);
  process.exit(1);
});
