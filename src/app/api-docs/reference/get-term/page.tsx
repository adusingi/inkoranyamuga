import { Endpoint } from "../../_components/Endpoint";

const BASE =
  process.env.NEXT_PUBLIC_SITE_URL ?? "https://inkoranyamuga.mobayilo.com";

export const metadata = { title: "Get Term Details — Inkoranyamuga API" };

export default function GetTermPage() {
  return (
    <Endpoint
      title="Get Term Details"
      method="GET"
      path="/api/terms/{entry_id}"
      url={`${BASE}/api/terms/rcha-it-000001`}
      description={
        <>
          <p>
            Fetch a single dictionary entry by its unique{" "}
            <code style={{ color: "var(--accent-strong)" }}>entry_id</code>.
            The response includes the Kinyarwanda headword, pronunciation,
            synonyms, English and French translations, the Kinyarwanda
            definition, source page in the printed dictionary, and the
            subject domain.
          </p>
          <p>
            IDs are stable — you can store them in your own database and
            link directly to entries.
          </p>
        </>
      }
      pathParams={[
        {
          name: "entry_id",
          type: "string",
          required: true,
          description: (
            <>
              The entry identifier, e.g.{" "}
              <code style={{ color: "var(--accent-strong)" }}>rcha-it-000001</code>.
            </>
          ),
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
  --url '${BASE}/api/terms/rcha-it-000001' \\
  --header 'accept: application/json' \\
  --header 'Authorization: Bearer ink_live_YOUR_API_KEY'`,
        },
        {
          label: "Node",
          code: `const url = "${BASE}/api/terms/rcha-it-000001";
const options = {
  method: "GET",
  headers: {
    accept: "application/json",
    Authorization: "Bearer ink_live_YOUR_API_KEY",
  },
};

const res = await fetch(url, options);
const entry = await res.json();
console.log(entry);`,
        },
        {
          label: "Python",
          code: `import requests

entry_id = "rcha-it-000001"
res = requests.get(
    f"${BASE}/api/terms/{entry_id}",
    headers={
        "accept": "application/json",
        "Authorization": "Bearer ink_live_YOUR_API_KEY",
    },
)
print(res.json())`,
        },
        {
          label: "Ruby",
          code: `require "uri"
require "net/http"

url = URI("${BASE}/api/terms/rcha-it-000001")
http = Net::HTTP.new(url.host, url.port)
http.use_ssl = true

req = Net::HTTP::Get.new(url)
req["accept"] = "application/json"
req["Authorization"] = "Bearer ink_live_YOUR_API_KEY"

puts http.request(req).read_body`,
        },
      ]}
      responses={[
        {
          status: "200",
          label: "OK",
          code: `{
  "entry_id": "rcha-it-000001",
  "headword_kin": "Uyobora sisitemu",
  "pronunciation": "u-yo-bo-ra",
  "synonym_kin": null,
  "english_terms": ["system administrator", "sysadmin"],
  "french_terms": ["administrateur système"],
  "definition_kin": "Umuntu ushinzwe...",
  "source_page": 9,
  "source_year": 2026,
  "domain_name": "Systems"
}`,
        },
        {
          status: "401",
          label: "Unauthorized",
          code: `{
  "error": "Unauthorized",
  "message": "API key required. Get one at /get-api-key"
}`,
        },
        {
          status: "404",
          label: "Not Found",
          code: `{
  "error": "Entry not found"
}`,
        },
      ]}
    />
  );
}
