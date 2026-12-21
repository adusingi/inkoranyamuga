import postgres from "postgres";

const connectionString =
  process.env.DATABASE_URL ||
  "postgresql://postgres:postgres@localhost:5436/inkoranyamuga";

// Singleton connection for the search module
let _client: ReturnType<typeof postgres> | null = null;
function getClient() {
  if (!_client) _client = postgres(connectionString);
  return _client;
}

export interface SearchEntry {
  entry_id: string;
  headword_kin: string;
  pronunciation: string | null;
  synonym_kin: string | null;
  english_terms: string[];
  french_terms: string[];
  definition_kin: string;
  source_page: number | null;
  source_year: number | null;
  domain_name: string | null;
}

export interface SearchResult {
  data: SearchEntry[];
  total: number;
  page: number;
  limit: number;
}

export interface SearchOptions {
  domain?: string;
  page?: number;
  limit?: number;
  letter?: string; // A–Z: filter entries whose headword starts with this letter
}

const MIN_SIMILARITY = 0.05;

export async function search(
  query: string,
  options: SearchOptions = {}
): Promise<SearchResult> {
  const client = getClient();
  const page = Math.max(1, options.page ?? 1);
  const limit = Math.min(100, Math.max(1, options.limit ?? 20));
  const offset = (page - 1) * limit;
  const domain = options.domain?.trim() || null;

  const trimmedQuery = query.trim();
  const letterRaw = (options.letter ?? "").trim().toUpperCase();
  const letter = letterRaw.length === 1 && letterRaw >= "A" && letterRaw <= "Z" ? letterRaw : null;

  let rows: SearchEntry[];
  let countResult: { total: number }[];

  // ── Letter browsing: ILIKE 'A%' filter ───────────────────────────────────
  if (letter && !trimmedQuery) {
    const pattern = letter + "%";
    if (domain) {
      rows = await client<SearchEntry[]>`
        SELECT
          e.entry_id, e.headword_kin, e.pronunciation, e.synonym_kin,
          e.english_terms, e.french_terms, e.definition_kin,
          e.source_page, e.source_year, d.name AS domain_name
        FROM entries e
        LEFT JOIN domains d ON d.id = e.domain_id
        WHERE e.headword_kin ILIKE ${pattern}
          AND d.name = ${domain}
        ORDER BY e.headword_kin
        LIMIT ${limit} OFFSET ${offset}
      `;
      countResult = await client<{ total: number }[]>`
        SELECT count(*)::int AS total
        FROM entries e
        LEFT JOIN domains d ON d.id = e.domain_id
        WHERE e.headword_kin ILIKE ${pattern}
          AND d.name = ${domain}
      `;
    } else {
      rows = await client<SearchEntry[]>`
        SELECT
          e.entry_id, e.headword_kin, e.pronunciation, e.synonym_kin,
          e.english_terms, e.french_terms, e.definition_kin,
          e.source_page, e.source_year, d.name AS domain_name
        FROM entries e
        LEFT JOIN domains d ON d.id = e.domain_id
        WHERE e.headword_kin ILIKE ${pattern}
        ORDER BY e.headword_kin
        LIMIT ${limit} OFFSET ${offset}
      `;
      countResult = await client<{ total: number }[]>`
        SELECT count(*)::int AS total FROM entries
        WHERE headword_kin ILIKE ${pattern}
      `;
    }
    return { data: rows, total: countResult[0]?.total ?? 0, page, limit };
  }

  if (!trimmedQuery) {
    // No query — return all entries sorted alphabetically
    if (domain) {
      rows = await client<SearchEntry[]>`
        SELECT
          e.entry_id, e.headword_kin, e.pronunciation, e.synonym_kin,
          e.english_terms, e.french_terms, e.definition_kin,
          e.source_page, e.source_year, d.name AS domain_name
        FROM entries e
        LEFT JOIN domains d ON d.id = e.domain_id
        WHERE d.name = ${domain}
        ORDER BY e.headword_kin
        LIMIT ${limit} OFFSET ${offset}
      `;
      countResult = await client<{ total: number }[]>`
        SELECT count(*)::int AS total
        FROM entries e
        LEFT JOIN domains d ON d.id = e.domain_id
        WHERE d.name = ${domain}
      `;
    } else {
      rows = await client<SearchEntry[]>`
        SELECT
          e.entry_id, e.headword_kin, e.pronunciation, e.synonym_kin,
          e.english_terms, e.french_terms, e.definition_kin,
          e.source_page, e.source_year, d.name AS domain_name
        FROM entries e
        LEFT JOIN domains d ON d.id = e.domain_id
        ORDER BY e.headword_kin
        LIMIT ${limit} OFFSET ${offset}
      `;
      countResult = await client<{ total: number }[]>`
        SELECT count(*)::int AS total FROM entries
      `;
    }
  } else {
    // Compute composite similarity score:
    // headword_kin has 2x weight, english_text and french_text 1x each
    if (domain) {
      rows = await client<SearchEntry[]>`
        SELECT
          e.entry_id, e.headword_kin, e.pronunciation, e.synonym_kin,
          e.english_terms, e.french_terms, e.definition_kin,
          e.source_page, e.source_year, d.name AS domain_name,
          (
            similarity(e.headword_kin, ${trimmedQuery}) * 2 +
            similarity(e.english_text, ${trimmedQuery}) +
            similarity(e.french_text, ${trimmedQuery})
          ) / 4 AS score
        FROM entries e
        LEFT JOIN domains d ON d.id = e.domain_id
        WHERE d.name = ${domain}
          AND (
            similarity(e.headword_kin, ${trimmedQuery}) > ${MIN_SIMILARITY}
            OR similarity(e.english_text, ${trimmedQuery}) > ${MIN_SIMILARITY}
            OR similarity(e.french_text, ${trimmedQuery}) > ${MIN_SIMILARITY}
          )
        ORDER BY score DESC, e.headword_kin
        LIMIT ${limit} OFFSET ${offset}
      `;
      countResult = await client<{ total: number }[]>`
        SELECT count(*)::int AS total
        FROM entries e
        LEFT JOIN domains d ON d.id = e.domain_id
        WHERE d.name = ${domain}
          AND (
            similarity(e.headword_kin, ${trimmedQuery}) > ${MIN_SIMILARITY}
            OR similarity(e.english_text, ${trimmedQuery}) > ${MIN_SIMILARITY}
            OR similarity(e.french_text, ${trimmedQuery}) > ${MIN_SIMILARITY}
          )
      `;
    } else {
      rows = await client<SearchEntry[]>`
        SELECT
          e.entry_id, e.headword_kin, e.pronunciation, e.synonym_kin,
          e.english_terms, e.french_terms, e.definition_kin,
          e.source_page, e.source_year, d.name AS domain_name,
          (
            similarity(e.headword_kin, ${trimmedQuery}) * 2 +
            similarity(e.english_text, ${trimmedQuery}) +
            similarity(e.french_text, ${trimmedQuery})
          ) / 4 AS score
        FROM entries e
        LEFT JOIN domains d ON d.id = e.domain_id
        WHERE
          similarity(e.headword_kin, ${trimmedQuery}) > ${MIN_SIMILARITY}
          OR similarity(e.english_text, ${trimmedQuery}) > ${MIN_SIMILARITY}
          OR similarity(e.french_text, ${trimmedQuery}) > ${MIN_SIMILARITY}
        ORDER BY score DESC, e.headword_kin
        LIMIT ${limit} OFFSET ${offset}
      `;
      countResult = await client<{ total: number }[]>`
        SELECT count(*)::int AS total
        FROM entries e
        WHERE
          similarity(e.headword_kin, ${trimmedQuery}) > ${MIN_SIMILARITY}
          OR similarity(e.english_text, ${trimmedQuery}) > ${MIN_SIMILARITY}
          OR similarity(e.french_text, ${trimmedQuery}) > ${MIN_SIMILARITY}
      `;
    }
  }

  return {
    data: rows,
    total: countResult[0]?.total ?? 0,
    page,
    limit,
  };
}
