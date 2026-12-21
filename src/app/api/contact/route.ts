import { NextRequest, NextResponse } from "next/server";

const EMAIL_RE = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;

export async function POST(req: NextRequest) {
  let body: unknown;
  try {
    body = await req.json();
  } catch {
    return NextResponse.json({ error: "Invalid request." }, { status: 400 });
  }

  const { name, email, message, entryId, suggestedTerm, purpose } =
    body as Record<string, unknown>;

  if (typeof name !== "string" || name.trim().length < 2)
    return NextResponse.json({ error: "Name is required." }, { status: 400 });
  if (typeof email !== "string" || !EMAIL_RE.test(email))
    return NextResponse.json({ error: "Valid email required." }, { status: 400 });
  if (typeof message !== "string" || message.trim().length < 10)
    return NextResponse.json({ error: "Message must be at least 10 characters." }, { status: 400 });

  const token = process.env.ZEPTOMAIL_TOKEN;
  const from = process.env.ZEPTOMAIL_FROM ?? "agent@mobayilo.com";
  const to = process.env.CONTACT_EMAIL;

  if (!token || !to)
    return NextResponse.json({ error: "Email service not configured." }, { status: 500 });

  const isApiKeyRotation = purpose === "api_key_rotation";

  const subject = isApiKeyRotation
    ? `[Inkoranyamuga] API key rotation request from ${name.trim()}`
    : entryId
      ? `[Inkoranyamuga] Correction: ${String(entryId).trim()}`
      : `[Inkoranyamuga] Feedback from ${name.trim()}`;

  const htmlbody = `
<div style="font-family:monospace;background:#0F172A;color:#e2e8f0;padding:40px 24px;max-width:600px">
  <h2 style="color:#22C55E;font-size:16px;margin:0 0 24px">Inkoranyamuga — ${isApiKeyRotation ? "API Key Rotation Request" : "Dictionary Feedback"}</h2>

  <p style="margin:0 0 8px"><span style="color:#64748B">Request type:</span> ${isApiKeyRotation ? "API key rotation" : "Dictionary feedback"}</p>
  ${!isApiKeyRotation && entryId ? `<p style="margin:0 0 8px"><span style="color:#64748B">Entry ID:</span> ${escapeHtml(String(entryId))}</p>` : ""}
  ${!isApiKeyRotation && suggestedTerm ? `<p style="margin:0 0 8px"><span style="color:#64748B">Suggested term:</span> ${escapeHtml(String(suggestedTerm))}</p>` : ""}
  <p style="margin:0 0 8px"><span style="color:#64748B">From:</span> ${escapeHtml(name.trim())} &lt;${escapeHtml(email.trim())}&gt;</p>

  <hr style="border:none;border-top:1px solid #253346;margin:20px 0">

  <p style="white-space:pre-wrap;color:#cbd5e1">${escapeHtml(message.trim())}</p>
</div>`;

  try {
    const res = await fetch("https://api.zeptomail.com/v1.1/email", {
      method: "POST",
      headers: {
        Authorization: token,
        "Content-Type": "application/json",
        Accept: "application/json",
      },
      body: JSON.stringify({
        from: { address: from, name: "Inkoranyamuga" },
        to: [{ email_address: { address: to, name: "Dictionary Team" } }],
        reply_to: [{ address: email.trim(), name: name.trim() }],
        subject,
        htmlbody,
      }),
    });

    if (!res.ok) {
      const text = await res.text();
      console.error("Zeptomail contact error:", text);
      return NextResponse.json({ error: "Failed to send message." }, { status: 500 });
    }

    return NextResponse.json({ success: true });
  } catch (err) {
    console.error("Contact form error:", err);
    return NextResponse.json({ error: "Failed to send message." }, { status: 500 });
  }
}

function escapeHtml(s: string): string {
  return s.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;");
}
