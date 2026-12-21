import { NextRequest, NextResponse } from "next/server";
import { verifyApiKey, checkRateLimit } from "./api-keys";

export async function requireApiKey(req: NextRequest): Promise<NextResponse | null> {
  const authHeader = req.headers.get("authorization");
  const xApiKey = req.headers.get("x-api-key");

  let key: string | null = null;
  if (authHeader?.startsWith("Bearer ")) key = authHeader.slice(7);
  else if (xApiKey) key = xApiKey;

  if (!key) {
    return NextResponse.json(
      {
        error: "Unauthorized",
        message: "API key required. Get one at /get-api-key",
        docs: "/api-docs",
      },
      { status: 401 }
    );
  }

  const record = await verifyApiKey(key);
  if (!record) {
    return NextResponse.json(
      { error: "Unauthorized", message: "Invalid or revoked API key." },
      { status: 401 }
    );
  }

  if (!checkRateLimit(record.keyHash)) {
    return NextResponse.json(
      {
        error: "Too Many Requests",
        message: "Rate limit exceeded: 30 requests/minute.",
        retry_after: 60,
      },
      { status: 429 }
    );
  }

  return null;
}
