import { NextRequest, NextResponse } from "next/server";
import { withAuth } from "@workos-inc/authkit-nextjs";
import { db } from "@/lib/db";
import { apiKeys } from "@/lib/db/schema";
import { eq } from "drizzle-orm";
import { generateApiKey } from "@/lib/api-keys";
import { sendApiKeyEmail } from "@/lib/email";

const EMAIL_RE = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;

export async function POST(req: NextRequest) {
  const session = await withAuth();
  if (!session.user) {
    return NextResponse.json({ error: "Sign in with a registered account first." }, { status: 401 });
  }
  if (!session.user.emailVerified) {
    return NextResponse.json({ error: "Verify your WorkOS email before requesting a key." }, { status: 403 });
  }

  let body: unknown;
  try {
    body = await req.json();
  } catch {
    return NextResponse.json({ error: "Invalid JSON body." }, { status: 400 });
  }

  const { name } = body as Record<string, unknown>;

  const workosEmail = session.user.email?.toLowerCase().trim();
  if (!workosEmail || !EMAIL_RE.test(workosEmail)) {
    return NextResponse.json({ error: "Signed-in account is missing a valid email address." }, { status: 400 });
  }

  const fallbackName =
    [session.user.firstName, session.user.lastName].filter(Boolean).join(" ").trim() ||
    session.user.email.split("@")[0];

  const cleanName =
    typeof name === "string" && name.trim().length >= 2 ? name.trim() : fallbackName;

  try {
    const existing = await db
      .select({ id: apiKeys.id, revokedAt: apiKeys.revokedAt })
      .from(apiKeys)
      .where(eq(apiKeys.email, workosEmail))
      .limit(1);

    if (existing.length > 0 && existing[0].revokedAt === null) {
      return NextResponse.json({
        success: true,
        message: "An active API key for this email already exists. Check your inbox, or contact us to rotate it.",
      });
    }

    const { key, prefix, hash } = generateApiKey();

    await db.insert(apiKeys).values({
      keyHash: hash,
      keyPrefix: prefix,
      name: cleanName,
      email: workosEmail,
    });

    try {
      await sendApiKeyEmail(workosEmail, cleanName, key);
    } catch (emailErr) {
      console.error("Email send failed, rolling back key:", emailErr);
      await db.delete(apiKeys).where(eq(apiKeys.keyHash, hash));
      return NextResponse.json(
        { error: "Failed to send API key email. Please try again." },
        { status: 500 }
      );
    }

    return NextResponse.json({ success: true, keyPrefix: prefix });
  } catch (err) {
    console.error("Key request error:", err);
    return NextResponse.json({ error: "Failed to generate API key." }, { status: 500 });
  }
}
