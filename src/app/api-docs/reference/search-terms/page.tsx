import { Endpoint } from "../../_components/Endpoint";

const BASE =
  process.env.NEXT_PUBLIC_SITE_URL ?? "https://inkoranyamuga.mobayilo.com";

export const metadata = { title: "Search Terms — Inkoranyamuga API" };

export default function SearchTermsPage() {
  return (
    <Endpoint
      title="Search Terms"
      method="GET"
      path="/api/terms?q={query}"
      url={`${BASE}/api/terms?q=server`}
      description={
        <>
          <p>
            Convenience guide for the search variant of{" "}
            <a
              href="/api-docs/reference/list-terms"
              style={{ color: "var(--accent)" }}
            >
              List Terms
            </a>
            . When the{" "}
            <code style={{ color: "var(--accent-strong)" }}>q</code> parameter
            is provided, results are scored against the four searchable
            fields (Kinyarwanda headword, English terms, French terms, and
            definition) and returned by descending relevance.
          </p>
          <p>
            Search is diacritic-insensitive and case-insensitive. Multi-word
            queries are matched in any order; quoting is not yet supported.
          </p>
        </>
      }
      queryParams={[
        {
          name: "q",
          type: "string",
          description: <>The search query. When omitted, all terms are returned alphabetically.</>,
        },
        {
          name: "domain",
          type: "string",
          description: (
            <>Optionally narrow to a single domain.</>
          ),
        },
        {
          name: "page",
          type: "integer",
          defaultValue: "1",
          description: <>Page number (1-indexed).</>,
        },
        {
          name: "limit",
          type: "integer",
          defaultValue: "20",
          description: <>Results per page. Max 100.</>,
        },
      ]}
      headers={[
        {
          name: "Authorization",
          type: "string",
          required: true,
          description: <>Bearer token with your API key.</>,
        },
      ]}
      samples={[
        {
          label: "Shell",
          code: `curl --request GET \\
  --url '${BASE}/api/terms?q=server&limit=10' \\
  --header 'accept: application/json' \\
  --header 'Authorization: Bearer ink_live_YOUR_API_KEY'`,
        },
        {
          label: "Node",
          code: `const params = new URLSearchParams({ q: "server", limit: "10" });
const res = await fetch(\`${BASE}/api/terms?\${params}\`, {
  headers: {
    accept: "application/json",
    Authorization: "Bearer ink_live_YOUR_API_KEY",
  },
});
const { data, total } = await res.json();
console.log(\`Found \${total} results\`);`,
        },
        {
          label: "Python",
          code: `import requests

res = requests.get(
    "${BASE}/api/terms",
    params={"q": "server", "limit": 10},
    headers={
        "accept": "application/json",
        "Authorization": "Bearer ink_live_YOUR_API_KEY",
    },
)
data = res.json()
print(f"Found {data['total']} results")`,
        },
      ]}
      responses={[
        {
          status: "200",
          label: "OK",
          code: `{
  "data": [
    {
      "entry_id": "rcha-it-000088",
      "headword_kin": "Seriveri",
      "english_terms": ["server"],
      "french_terms": ["serveur"],
      "definition_kin": "Mudasobwa itanga serivisi...",
      "source_page": 102,
      "domain_name": "Networking"
    }
  ],
  "total": 4,
  "page": 1,
  "limit": 10
}`,
        },
      ]}
    />
  );
}
