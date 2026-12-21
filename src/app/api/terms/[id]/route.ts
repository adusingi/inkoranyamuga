import { NextRequest, NextResponse } from "next/server";
import postgres from "postgres";
import { requireApiKey } from "@/lib/api-auth";

const client = postgres(
  process.env.DATABASE_URL ||
    "postgresql://postgres:postgres@localhost:5436/inkoranyamuga"
);

export async function GET(
  req: NextRequest,
  { params }: { params: Promise<{ id: string }> }
) {
  const authError = await requireApiKey(req);
  if (authError) return authError;

  const { id } = await params;

  try {
    const rows = await client`
      SELECT
        e.entry_id, e.headword_kin, e.pronunciation, e.synonym_kin,
        e.english_terms, e.french_terms, e.definition_kin,
        e.source_page, e.source_year, d.name AS domain_name
      FROM entries e
      LEFT JOIN domains d ON d.id = e.domain_id
      WHERE e.entry_id = ${id}
      LIMIT 1
    `;

    if (rows.length === 0) {
      return NextResponse.json({ error: "Entry not found" }, { status: 404 });
    }

    return NextResponse.json(rows[0]);
  } catch (err) {
    console.error("Entry fetch error:", err);
    return NextResponse.json({ error: "Failed to fetch entry" }, { status: 500 });
  }
}
