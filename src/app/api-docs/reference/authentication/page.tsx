import Link from "next/link";
import { CodeTabs } from "../../CodeTabs";

const BASE =
  process.env.NEXT_PUBLIC_SITE_URL ?? "https://inkoranyamuga.mobayilo.com";

export const metadata = {
  title: "Authentication — Inkoranyamuga API",
};

export default function AuthenticationPage() {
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
        Authentication
      </h1>
      <p className="text-[14px] mb-10" style={{ color: "var(--muted)" }}>
        Every Inkoranyamuga API request must be authenticated with an API key.
        Keys identify your application, enforce rate limits, and let us
        contact you if something goes wrong.
      </p>

      <Section title="API key format">
        <p>
          Keys are prefixed strings issued at <Link href="/get-api-key" style={{ color: "var(--accent)" }}>/get-api-key</Link>:
        </p>
        <pre
          className="p-4 rounded text-[12.5px] overflow-x-auto m-0"
          style={{
            background: "var(--panel)",
            border: "1px solid var(--line)",
            color: "var(--accent)",
          }}
        >
{`ink_live_a1b2c3d4e5f6...`}
        </pre>
        <p>
          Treat keys as secrets. Never embed them in client-side code, public
          repos, or mobile apps shipped to end users. If a key leaks, revoke
          it and request a new one immediately.
        </p>
      </Section>

      <Section title="Passing the key">
        <p>
          We support two transports — pick whichever is more convenient for
          your client. Both are equivalent.
        </p>

        <p
          className="text-[10px] uppercase tracking-[0.18em] mt-6 mb-2"
          style={{ color: "var(--muted-soft)" }}
        >
          1. Bearer token (recommended)
        </p>
        <CodeTabs
          tabs={[
            {
              label: "curl",
              code: `curl ${BASE}/api/terms \\
  -H "Authorization: Bearer ink_live_YOUR_API_KEY"`,
            },
            {
              label: "Node.js",
              code: `await fetch("${BASE}/api/terms", {
  headers: { Authorization: "Bearer ink_live_YOUR_API_KEY" },
});`,
            },
            {
              label: "Python",
              code: `requests.get(
    "${BASE}/api/terms",
    headers={"Authorization": "Bearer ink_live_YOUR_API_KEY"},
)`,
            },
          ]}
        />

        <p
          className="text-[10px] uppercase tracking-[0.18em] mt-6 mb-2"
          style={{ color: "var(--muted-soft)" }}
        >
          2. X-API-Key header
        </p>
        <CodeTabs
          tabs={[
            {
              label: "curl",
              code: `curl ${BASE}/api/terms \\
  -H "X-API-Key: ink_live_YOUR_API_KEY"`,
            },
          ]}
        />
      </Section>

      <Section title="Verifying your key">
        <p>
          The fastest way to confirm a key works is to hit{" "}
          <code style={{ color: "var(--accent-strong)" }}>/api/domains</code> —
          a small endpoint that returns the list of subject domains.
        </p>
        <CodeTabs
          tabs={[
            {
              label: "curl",
              code: `curl -i ${BASE}/api/domains \\
  -H "Authorization: Bearer ink_live_YOUR_API_KEY"

# HTTP/1.1 200 OK
# Content-Type: application/json
#
# { "data": [ { "id": 1, "name": "Data Management" }, ... ] }`,
            },
          ]}
        />
      </Section>

      <Section title="Rotating & revoking keys">
        <ul className="space-y-2 list-disc pl-5">
          <li>
            Visit <Link href="/get-api-key" style={{ color: "var(--accent)" }}>/get-api-key</Link> to issue a new key.
          </li>
          <li>
            To revoke a key, email{" "}
            <a href="mailto:support@inkoranyamuga.mobayilo.com" style={{ color: "var(--accent)" }}>
              support@inkoranyamuga.mobayilo.com
            </a>{" "}
            with the prefix (first 12 characters).
          </li>
          <li>
            Revoked keys return{" "}
            <code style={{ color: "var(--accent-strong)" }}>401 Unauthorized</code> immediately.
          </li>
        </ul>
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
