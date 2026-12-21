const ZEPTOMAIL_URL = "https://api.zeptomail.com/v1.1/email";

export async function sendApiKeyEmail(
  to: string,
  name: string,
  apiKey: string
): Promise<void> {
  const token = process.env.ZEPTOMAIL_TOKEN;
  const from = process.env.ZEPTOMAIL_FROM ?? "agent@mobayilo.com";

  if (!token) throw new Error("ZEPTOMAIL_TOKEN is not set");

  const res = await fetch(ZEPTOMAIL_URL, {
    method: "POST",
    headers: {
      Authorization: token,
      "Content-Type": "application/json",
      Accept: "application/json",
    },
    body: JSON.stringify({
      from: { address: from, name: "Inkoranyamuga API" },
      to: [{ email_address: { address: to, name } }],
      subject: "Your Inkoranyamuga API Key",
      htmlbody: buildHtml(name, apiKey),
    }),
  });

  if (!res.ok) {
    const text = await res.text();
    throw new Error(`Zeptomail ${res.status}: ${text}`);
  }
}

function buildHtml(name: string, key: string): string {
  return `<!DOCTYPE html>
<html>
<head><meta charset="UTF-8"><meta name="viewport" content="width=device-width,initial-scale=1"></head>
<body style="margin:0;padding:0;background:#0F172A;font-family:'Courier New',monospace">
  <table width="100%" cellpadding="0" cellspacing="0" style="background:#0F172A;padding:48px 24px">
    <tr><td align="center">
      <table width="560" cellpadding="0" cellspacing="0" style="max-width:560px;width:100%">

        <!-- Header -->
        <tr><td style="padding-bottom:32px">
          <div style="display:inline-flex;align-items:center;gap:10px">
            <div style="width:28px;height:28px;background:#22C55E;border-radius:6px;display:inline-block;line-height:28px;text-align:center">
              <span style="color:#0F172A;font-size:16px;font-weight:bold">I</span>
            </div>
            <span style="color:#F1F5F9;font-size:16px;font-weight:600">Inkoranyamuga</span>
            <span style="color:#64748B;font-size:11px;text-transform:uppercase;letter-spacing:0.1em">API</span>
          </div>
        </td></tr>

        <!-- Body -->
        <tr><td style="background:#1E293B;border:1px solid #253346;border-radius:12px;padding:32px">
          <p style="color:#94A3B8;font-size:13px;margin:0 0 8px">Hi ${escapeHtml(name)},</p>
          <p style="color:#F1F5F9;font-size:15px;font-weight:600;margin:0 0 8px">Your API key is ready</p>
          <p style="color:#64748B;font-size:13px;margin:0 0 28px">Store it securely — it will not be shown again.</p>

          <!-- Key box -->
          <div style="background:#0F172A;border:1px solid #253346;border-radius:8px;padding:20px;margin-bottom:28px">
            <p style="color:#64748B;font-size:10px;text-transform:uppercase;letter-spacing:0.14em;margin:0 0 10px">Secret API Key</p>
            <code style="color:#22C55E;font-size:13px;word-break:break-all;line-height:1.6">${key}</code>
          </div>

          <!-- Usage -->
          <p style="color:#64748B;font-size:12px;margin:0 0 12px;text-transform:uppercase;letter-spacing:0.1em">Quick start</p>
          <pre style="background:#0F172A;border:1px solid #253346;border-radius:6px;padding:16px;font-size:12px;color:#94A3B8;overflow:auto;margin:0 0 28px;white-space:pre-wrap">curl https://inkoranyamuga.mobayilo.com/api/terms \\
  -H "Authorization: Bearer ${key}"</pre>

          <!-- Limits -->
          <div style="border-top:1px solid #253346;padding-top:20px">
            <table width="100%" cellpadding="0" cellspacing="0">
              <tr>
                <td style="color:#64748B;font-size:12px">Rate limit</td>
                <td style="color:#94A3B8;font-size:12px;text-align:right">30 req / min</td>
              </tr>
            </table>
          </div>
        </td></tr>

        <!-- Footer -->
        <tr><td style="padding-top:24px">
          <p style="color:#475569;font-size:12px;margin:0">
            <a href="https://inkoranyamuga.mobayilo.com/api-docs" style="color:#64748B;text-decoration:underline">API Documentation</a>
            &nbsp;·&nbsp;
            <a href="https://inkoranyamuga.mobayilo.com/contact" style="color:#64748B;text-decoration:underline">Contact</a>
          </p>
        </td></tr>

      </table>
    </td></tr>
  </table>
</body>
</html>`;
}

function escapeHtml(s: string): string {
  return s.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;");
}
