import { Endpoint } from "../../_components/Endpoint";

const BASE =
  process.env.NEXT_PUBLIC_SITE_URL ?? "https://inkoranyamuga.mobayilo.com";

export const metadata = { title: "List Domains — Inkoranyamuga API" };

export default function ListDomainsPage() {
  return (
    <Endpoint
      title="List Domains"
      method="GET"
      path="/api/domains"
      url={`${BASE}/api/domains`}
      description={
        <>
          <p>
            Returns the complete list of subject domains used to categorize
            dictionary entries. Use the{" "}
            <code style={{ color: "var(--accent-strong)" }}>name</code> field
            as the value for the{" "}
            <code style={{ color: "var(--accent-strong)" }}>domain</code>{" "}
            filter on{" "}
            <a
              href="/api-docs/reference/list-terms"
              style={{ color: "var(--accent)" }}
            >
              List Terms
            </a>
            .
          </p>
          <p>
            The list is small (under 30 entries) and stable — safe to cache
            on the client for the duration of a session.
          </p>
        </>
      }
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
  --url '${BASE}/api/domains' \\
  --header 'accept: application/json' \\
  --header 'Authorization: Bearer ink_live_YOUR_API_KEY'`,
        },
        {
          label: "Node",
          code: `const res = await fetch("${BASE}/api/domains", {
  headers: {
    accept: "application/json",
    Authorization: "Bearer ink_live_YOUR_API_KEY",
  },
});
const { data } = await res.json();
console.log(data);`,
        },
        {
          label: "Python",
          code: `import requests

res = requests.get(
    "${BASE}/api/domains",
    headers={
        "accept": "application/json",
        "Authorization": "Bearer ink_live_YOUR_API_KEY",
    },
)
domains = res.json()["data"]
print(domains)`,
        },
        {
          label: "Ruby",
          code: `require "uri"
require "net/http"

url = URI("${BASE}/api/domains")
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
  "data": [
    { "id": 1, "name": "Data Management" },
    { "id": 2, "name": "Networking" },
    { "id": 3, "name": "Operating Systems" },
    { "id": 4, "name": "Programming" },
    { "id": 5, "name": "Security" },
    { "id": 6, "name": "Systems" }
  ]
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
      ]}
    />
  );
}
