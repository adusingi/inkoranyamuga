import { NextRequest, NextResponse } from "next/server";
import { search } from "@/lib/search";
import { requireApiKey } from "@/lib/api-auth";

export async function GET(req: NextRequest) {
  const authError = await requireApiKey(req);
  if (authError) return authError;

  const { searchParams } = req.nextUrl;
  const q = searchParams.get("q") ?? "";
  const domain = searchParams.get("domain") ?? undefined;
  const letter = searchParams.get("letter") ?? undefined;
  const page = parseInt(searchParams.get("page") ?? "1", 10);
  const limit = parseInt(searchParams.get("limit") ?? "20", 10);

  try {
    const result = await search(q, { domain, letter, page, limit });
    return NextResponse.json(result);
  } catch (err) {
    console.error("Search error:", err);
    return NextResponse.json({ error: "Search failed" }, { status: 500 });
  }
}
