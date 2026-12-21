import { CodeTabs } from "../../CodeTabs";

export const metadata = { title: "Rate Limits — Inkoranyamuga API" };

export default function RateLimitsPage() {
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
        Rate Limits
      </h1>
      <p className="text-[14px] mb-10" style={{ color: "var(--muted)" }}>
        Rate limits protect the service from abuse and keep response times low
        for everyone. The default quota is generous and covers most
        applications without throttling.
      </p>

      <Section title="Default quota">
        <p>
          Every API key is limited to <strong style={{ color: "var(--foreground)" }}>30 requests per minute</strong>{" "}
          on a 60-second rolling window. The limit applies across all endpoints combined.
        </p>
      </Section>

      <Section title="Handling 429 Too Many Requests">
        <p>
          When the limit is exceeded, the API returns{" "}
          <code style={{ color: "var(--accent-strong)" }}>429 Too Many Requests</code>{" "}
          with a JSON body. The <code style={{ color: "var(--accent-strong)" }}>retry_after</code> field
          tells you how many seconds to wait before retrying.
        </p>
        <CodeTabs
          tabs={[
            {
              label: "Response",
              code: `HTTP/1.1 429 Too Many Requests
Content-Type: application/json

{
  "error": "Too Many Requests",
  "message": "Rate limit exceeded: 30 requests/minute.",
  "retry_after": 60
}`,
            },
            {
              label: "Node.js retry",
              code: `async function fetchWithRetry(url, opts, max = 3) {
  for (let i = 0; i <= max; i++) {
    const res = await fetch(url, opts);
    if (res.status !== 429) return res;
    const data = await res.json();
    const wait = data.retry_after ?? 60;
    await new Promise(r => setTimeout(r, wait * 1000));
  }
  throw new Error("Exceeded retry budget");
}`,
            },
          ]}
        />
      </Section>

      <Section title="Need higher limits?">
        <p>
          We accommodate research, education, and production use cases — get
          in touch via the{" "}
          <a href="/contact" style={{ color: "var(--accent)" }}>
            contact page
          </a>{" "}
          with a brief description of your project.
        </p>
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
