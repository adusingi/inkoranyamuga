import { NextRequest, NextResponse } from "next/server";
import postgres from "postgres";
import { requireApiKey } from "@/lib/api-auth";

const client = postgres(
  process.env.DATABASE_URL ||
    "postgresql://postgres:postgres@localhost:5436/inkoranyamuga"
);

export async function GET(req: NextRequest) {
  const authError = await requireApiKey(req);
  if (authError) return authError;

  try {
    const rows = await client`
      SELECT id, name FROM domains ORDER BY name
    `;
    return NextResponse.json({ data: rows });
  } catch (err) {
    console.error("Domains fetch error:", err);
    return NextResponse.json({ error: "Failed to fetch domains" }, { status: 500 });
  }
}
