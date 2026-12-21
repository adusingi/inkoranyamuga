import { CodeTabs } from "../../CodeTabs";

export const metadata = { title: "Errors — Inkoranyamuga API" };

export default function ErrorsPage() {
  return (
    <div className="max-w-4xl px-5 sm:px-10 py-8 pb-24">
      <p
        className="text-[10px] uppercase tracking-[0.18em] mb-3"
        style={{ color: "var(--muted-soft)" }}
      >
        Getting Started
      </p>
      <h1
        className="font-display font-[700] leading-[1.05] tracking-tight mb-4"
        style={{
          fontSize: "clamp(1.8rem, 4.5vw, 2.6rem)",
          color: "var(--foreground)",
        }}
      >
        Errors
      </h1>
      <p className="text-[14px] mb-10" style={{ color: "var(--muted)" }}>
        The API uses conventional HTTP status codes to signal success or
        failure. Codes in the 2xx range indicate success, 4xx indicate a
        problem with the request, and 5xx indicate a problem on our side.
      </p>

      <Section title="Error response shape">
        <p>Every error body has the same shape:</p>
        <CodeTabs
          tabs={[
            {
              label: "Schema",
              code: `{
  "error": string,      // Short machine-friendly code
  "message": string,    // Human-readable explanation
  "docs"?: string,      // Optional link to relevant docs page
  "retry_after"?: int   // Present on 429, in seconds
}`,
            },
          ]}
        />
      </Section>

      <Section title="Status codes">
        <div
          className="overflow-x-auto rounded"
          style={{ border: "1px solid var(--line)" }}
        >
          <table className="w-full text-[12px] border-collapse">
            <thead>
              <tr style={{ background: "var(--panel-soft)" }}>
                {["Status", "Code", "Meaning"].map((h) => (
                  <th
                    key={h}
                    className="text-left px-4 py-2.5 text-[10px] uppercase tracking-[0.14em] font-medium"
                    style={{
                      color: "var(--muted-soft)",
                      borderBottom: "1px solid var(--line)",
                    }}
                  >
                    {h}
                  </th>
                ))}
              </tr>
            </thead>
            <tbody>
              {[
                ["200", "OK", "Request succeeded"],
                ["400", "Bad Request", "Missing or invalid query parameter"],
                ["401", "Unauthorized", "Missing, invalid, or revoked API key"],
                ["404", "Not Found", "The requested resource does not exist"],
                ["429", "Too Many Requests", "Rate limit exceeded"],
                ["500", "Server Error", "Unexpected server-side error"],
              ].map((row, i) => (
                <tr
                  key={row[0]}
                  style={{ borderTop: i > 0 ? "1px solid var(--line)" : undefined }}
                >
                  <td className="px-4 py-2.5">
                    <span
                      style={{
                        color: row[0].startsWith("2") ? "#22C55E" : "#EF4444",
                        fontWeight: 600,
                      }}
                    >
                      {row[0]}
                    </span>
                  </td>
                  <td className="px-4 py-2.5" style={{ color: "var(--muted)" }}>
                    <code>{row[1]}</code>
                  </td>
                  <td className="px-4 py-2.5" style={{ color: "var(--muted)" }}>
                    {row[2]}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </Section>

      <Section title="Examples">
        <CodeTabs
          tabs={[
            {
              label: "401 Unauthorized",
              code: `HTTP/1.1 401 Unauthorized
Content-Type: application/json

{
  "error": "Unauthorized",
  "message": "API key required. Get one at /get-api-key",
  "docs": "/api-docs"
}`,
            },
            {
              label: "404 Not Found",
              code: `HTTP/1.1 404 Not Found
Content-Type: application/json

{
  "error": "Entry not found"
}`,
            },
            {
              label: "429 Too Many Requests",
              code: `HTTP/1.1 429 Too Many Requests
Content-Type: application/json

{
  "error": "Too Many Requests",
  "message": "Rate limit exceeded: 30 requests/minute.",
  "retry_after": 60
}`,
            },
            {
              label: "500 Server Error",
              code: `HTTP/1.1 500 Internal Server Error
Content-Type: application/json

{
  "error": "Search failed"
}`,
            },
          ]}
        />
      </Section>
    </div>
  );
}

function Section({
  title,
  children,
}: {
  title: string;
  children: React.ReactNode;
}) {
  return (
    <section className="mb-12">
      <h2
        className="font-display font-[600] tracking-tight mb-4 pb-2"
        style={{
          fontSize: "1.3rem",
          color: "var(--foreground)",
          borderBottom: "1px solid var(--line)",
        }}
      >
        {title}
      </h2>
      <div
        className="text-[13.5px] leading-relaxed space-y-4"
        style={{ color: "var(--muted)" }}
      >
        {children}
      </div>
    </section>
  );
}
