import Link from "next/link";
import { CodeTabs } from "./CodeTabs";

const BASE =
  process.env.NEXT_PUBLIC_SITE_URL ?? "https://inkoranyamuga.mobayilo.com";

export default function ApiDocsIntroPage() {
  return (
    <div className="max-w-4xl px-5 sm:px-10 py-8 pb-24">
      <p
        className="text-[10px] uppercase tracking-[0.18em] mb-3"
        style={{ color: "var(--muted-soft)" }}
      >
        Getting Started
      </p>

      <div className="flex items-center gap-3 mb-3">
        <h1
          className="font-display font-[700] leading-[0.95] tracking-tight"
          style={{
            fontSize: "clamp(2rem, 5vw, 2.8rem)",
            color: "var(--foreground)",
          }}
        >
          Introduction
        </h1>
        <span
          className="inline-flex items-center rounded-full px-2.5 py-0.5 text-[10px] font-semibold uppercase tracking-widest"
          style={{
            background: "var(--accent-wash)",
            color: "var(--accent-strong)",
          }}
        >
          v1
        </span>
      </div>

      <p className="text-[14px] mb-10" style={{ color: "var(--muted)" }}>
        Welcome to the <strong>Inkoranyamuga API</strong>. Programmatic access to
        1,356 Kinyarwanda IT terms with English and French translations,
        published by the{" "}
        <a
          href="https://www.rwandaheritage.gov.rw/"
          target="_blank"
          rel="noopener noreferrer"
          style={{ color: "var(--accent)" }}
        >
          Rwanda Cultural Heritage Academy (RCHA)
        </a>
        .
      </p>

      <Section title="Overview">
        <p>
          The Inkoranyamuga API is a JSON REST API. All endpoints return JSON
          and accept standard HTTP verbs. You authenticate by passing your
          personal API key as a Bearer token in the{" "}
          <Code>Authorization</Code> header. Keys are free — no credit card
          required.
        </p>
        <InfoBox>
          <p
            className="text-[10px] uppercase tracking-[0.18em] mb-1.5"
            style={{ color: "var(--muted-soft)" }}
          >
            Base URL
          </p>
          <code className="text-[13px]" style={{ color: "var(--accent)" }}>
            {BASE}
          </code>
        </InfoBox>
      </Section>
      <Section title="Quick start">
        <p>
          Below is a complete example: fetch the first page of results for the
          query <Code>database</Code>. Swap in your own API key and try it.
        </p>
        <CodeTabs
          tabs={[
            {
              label: "curl",
              code: `curl "${BASE}/api/terms?q=database&limit=5" \\
  -H "Authorization: Bearer ink_live_YOUR_API_KEY"`,
            },
            {
              label: "Node.js",
              code: `const res = await fetch(
  "${BASE}/api/terms?q=database&limit=5",
  { headers: { Authorization: "Bearer ink_live_YOUR_API_KEY" } }
);
const data = await res.json();
console.log(data);`,
            },
            {
              label: "Python",
              code: `import requests

res = requests.get(
    "${BASE}/api/terms",
    params={"q": "database", "limit": 5},
    headers={"Authorization": "Bearer ink_live_YOUR_API_KEY"},
)
print(res.json())`,
            },
            {
              label: "PHP",
              code: `<?php
$ch = curl_init("${BASE}/api/terms?q=database&limit=5");
curl_setopt($ch, CURLOPT_RETURNTRANSFER, true);
curl_setopt($ch, CURLOPT_HTTPHEADER, [
    "Authorization: Bearer ink_live_YOUR_API_KEY",
]);
$response = curl_exec($ch);
curl_close($ch);
echo $response;`,
            },
            {
              label: "Ruby",
              code: `require "net/http"
require "uri"

uri = URI("${BASE}/api/terms?q=database&limit=5")
req = Net::HTTP::Get.new(uri)
req["Authorization"] = "Bearer ink_live_YOUR_API_KEY"
res = Net::HTTP.start(uri.hostname, uri.port, use_ssl: true) { |h| h.request(req) }
puts res.body`,
            },
          ]}
        />
      </Section>

      <Section title="Conventions">
        <ul className="space-y-2 list-disc pl-5">
          <li>
            All requests and responses use <Code>application/json</Code>.
          </li>
          <li>
            Timestamps, when returned, use ISO&nbsp;8601 in UTC.
          </li>
          <li>
            List endpoints are paginated with <Code>page</Code> and{" "}
            <Code>limit</Code> query parameters. The maximum{" "}
            <Code>limit</Code> is <strong>100</strong>.
          </li>
          <li>
            Successful responses use status <Code>200</Code>. Errors return a
            JSON body with <Code>error</Code> and <Code>message</Code> fields.
            See <Link href="/api-docs/reference/errors" style={{ color: "var(--accent)" }}>Errors</Link>.
          </li>
          <li>
            All clients must authenticate. See{" "}
            <Link
              href="/api-docs/reference/authentication"
              style={{ color: "var(--accent)" }}
            >
              Authentication
            </Link>
            .
          </li>
        </ul>
      </Section>

      <Section title="Endpoint summary">
        <div
          className="overflow-x-auto rounded"
          style={{ border: "1px solid var(--line)" }}
        >
          <table className="w-full text-[12.5px] border-collapse">
            <thead>
              <tr style={{ background: "var(--panel-soft)" }}>
                {["Method", "Path", "Description"].map((h) => (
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
              {(
                [
                  ["GET", "/api/terms", "List & search terms", "/api-docs/reference/list-terms"],
                  ["GET", "/api/terms/:id", "Get a single term", "/api-docs/reference/get-term"],
                  ["GET", "/api/domains", "List domains", "/api-docs/reference/list-domains"],
                ] as const
              ).map(([m, p, d, href], i) => (
                <tr
                  key={p}
                  style={{
                    borderTop: i > 0 ? "1px solid var(--line)" : undefined,
                  }}
                >
                  <td className="px-4 py-2.5">
                    <span
                      className="text-[10px] font-semibold uppercase tracking-wider px-2 py-0.5 rounded"
                      style={{ background: "#22C55E", color: "#0F172A" }}
                    >
                      {m}
                    </span>
                  </td>
                  <td className="px-4 py-2.5">
                    <Link
                      href={href}
                      style={{
                        color: "var(--accent)",
                        fontFamily: "var(--font-mono)",
                      }}
                    >
                      {p}
                    </Link>
                  </td>
                  <td className="px-4 py-2.5" style={{ color: "var(--muted)" }}>
                    {d}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </Section>

      {/* CTA */}
      <div
        className="mt-12 rounded-2xl p-6 sm:p-8 flex flex-col sm:flex-row items-start sm:items-center justify-between gap-5"
        style={{
          background: "var(--panel)",
          border: "1px solid var(--line)",
        }}
      >
        <div>
          <p
            className="text-[14px] font-semibold mb-1"
            style={{ color: "var(--foreground)" }}
          >
            Ready to build?
          </p>
          <p className="text-[13px]" style={{ color: "var(--muted)" }}>
            Get your free API key in 30 seconds.
          </p>
        </div>
        <Link
          href="/get-api-key"
          className="flex-shrink-0 px-5 py-2.5 text-[12px] uppercase tracking-[0.12em] font-semibold"
          style={{ background: "var(--accent)", color: "var(--background)" }}
        >
          Get API Key →
        </Link>
      </div>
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
          fontSize: "1.4rem",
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

function Code({ children }: { children: React.ReactNode }) {
  return (
    <code style={{ color: "var(--accent-strong)" }}>{children}</code>
  );
}

function InfoBox({ children }: { children: React.ReactNode }) {
  return (
    <div
      className="px-4 py-3 rounded"
      style={{
        background: "var(--panel)",
        border: "1px solid var(--line)",
      }}
    >
      {children}
    </div>
  );
}
