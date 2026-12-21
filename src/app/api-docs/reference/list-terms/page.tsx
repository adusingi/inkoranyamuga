import { Endpoint } from "../../_components/Endpoint";

const BASE =
  process.env.NEXT_PUBLIC_SITE_URL ?? "https://inkoranyamuga.mobayilo.com";

export const metadata = { title: "List Terms — Inkoranyamuga API" };

export default function ListTermsPage() {
  return (
    <Endpoint
      title="List Terms"
      method="GET"
      path="/api/terms"
      url={`${BASE}/api/terms`}
      description={
        <>
          <p>
            Search and browse dictionary entries. The endpoint runs a
            full-text query across Kinyarwanda headwords, English
            translations, French translations, and Kinyarwanda definitions.
            Results are ranked by relevance when{" "}
            <code style={{ color: "var(--accent-strong)" }}>q</code> is set,
            otherwise alphabetically by headword.
          </p>
          <p>
            Combine <code style={{ color: "var(--accent-strong)" }}>q</code>{" "}
            with <code style={{ color: "var(--accent-strong)" }}>domain</code>{" "}
            or <code style={{ color: "var(--accent-strong)" }}>letter</code>{" "}
            to narrow results. All filters are AND-ed together.
          </p>
        </>
      }
      queryParams={[
        {
          name: "q",
          type: "string",
          description: (
            <>Search query. Matches across headword, English, French, and definition.</>
          ),
        },
        {
          name: "domain",
          type: "string",
          description: (
            <>
              Restrict results to a domain name (case-insensitive). Use{" "}
              <code style={{ color: "var(--accent-strong)" }}>GET /api/domains</code> to list valid values.
            </>
          ),
        },
        {
          name: "letter",
          type: "string",
          description: (
            <>Restrict results to entries whose Kinyarwanda headword starts with this letter (A–Z).</>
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
          description: <>Results per page. Min 1, max 100.</>,
        },
      ]}
      headers={[
        {
          name: "Authorization",
          type: "string",
          required: true,
          description: (
            <>
              Bearer token. Format:{" "}
              <code style={{ color: "var(--accent-strong)" }}>Bearer ink_live_…</code>
            </>
          ),
        },
        {
          name: "Accept",
          type: "string",
          description: (
            <>
              Should be{" "}
              <code style={{ color: "var(--accent-strong)" }}>application/json</code>.
            </>
          ),
        },
      ]}
      samples={[
        {
          label: "Shell",
          code: `curl --request GET \\
  --url '${BASE}/api/terms?q=database&page=1&limit=5' \\
  --header 'accept: application/json' \\
  --header 'Authorization: Bearer ink_live_YOUR_API_KEY'`,
        },
        {
          label: "Node",
          code: `const url = "${BASE}/api/terms?q=database&page=1&limit=5";
const options = {
  method: "GET",
  headers: {
    accept: "application/json",
    Authorization: "Bearer ink_live_YOUR_API_KEY",
  },
};

const res = await fetch(url, options);
const json = await res.json();
console.log(json);`,
        },
        {
          label: "Python",
          code: `import requests

url = "${BASE}/api/terms"
headers = {
    "accept": "application/json",
    "Authorization": "Bearer ink_live_YOUR_API_KEY",
}
params = {"q": "database", "page": 1, "limit": 5}

response = requests.get(url, headers=headers, params=params)
print(response.json())`,
        },
        {
          label: "Ruby",
          code: `require "uri"
require "net/http"

url = URI("${BASE}/api/terms?q=database&page=1&limit=5")
http = Net::HTTP.new(url.host, url.port)
http.use_ssl = true

req = Net::HTTP::Get.new(url)
req["accept"] = "application/json"
req["Authorization"] = "Bearer ink_live_YOUR_API_KEY"

puts http.request(req).read_body`,
        },
        {
          label: "PHP",
          code: `<?php
$curl = curl_init();
curl_setopt_array($curl, [
  CURLOPT_URL => "${BASE}/api/terms?q=database&page=1&limit=5",
  CURLOPT_RETURNTRANSFER => true,
  CURLOPT_CUSTOMREQUEST => "GET",
  CURLOPT_HTTPHEADER => [
    "accept: application/json",
    "Authorization: Bearer ink_live_YOUR_API_KEY",
  ],
]);
$response = curl_exec($curl);
curl_close($curl);
echo $response;`,
        },
      ]}
      responses={[
        {
          status: "200",
          label: "OK",
          code: `{
  "data": [
    {
      "entry_id": "rcha-it-000123",
      "headword_kin": "Ububiko bw'amakuru",
      "pronunciation": null,
      "synonym_kin": null,
      "english_terms": ["database", "data store"],
      "french_terms": ["base de données"],
      "definition_kin": "Uburyo bwo kubika amakuru...",
      "source_page": 45,
      "source_year": 2026,
      "domain_name": "Data Management"
    }
  ],
  "total": 12,
  "page": 1,
  "limit": 5
}`,
        },
        {
          status: "401",
          label: "Unauthorized",
          code: `{
  "error": "Unauthorized",
  "message": "API key required. Get one at /get-api-key",
  "docs": "/api-docs/reference/authentication"
}`,
        },
        {
          status: "429",
          label: "Too Many Requests",
          code: `{
  "error": "Too Many Requests",
  "message": "Rate limit exceeded: 30 requests/minute.",
  "retry_after": 47
}`,
        },
      ]}
    />
  );
}
