// The official MCP TypeScript client against the Worker: in each mode it
// lists the tools and calls all four, without a key and with one.
//
//   node mcp_client.mjs http://127.0.0.1:8791 [key]
import { Client, StreamableHTTPClientTransport } from "@modelcontextprotocol/client";

const base = (process.argv[2] ?? "http://127.0.0.1:8791").replace(/\/+$/, "");
const key = process.argv[3];
const TOOLS = ["get_term", "list_domains", "search_terms", "translate_term"];

function expect(condition, message) {
  if (!condition) throw new Error(message);
}

async function run(mode, withKey) {
  const client = new Client({ name: "ink-conformance", version: "1.0.0" }, { versionNegotiation: { mode } });
  const requestInit = withKey ? { headers: { authorization: `Bearer ${key}` } } : undefined;
  await client.connect(new StreamableHTTPClientTransport(new URL(`${base}/mcp`), { requestInit }));
  try {
    const { tools } = await client.listTools();
    const names = tools.map((t) => t.name).sort();
    expect(JSON.stringify(names) === JSON.stringify(TOOLS), `tools/list: ${names}`);
    const call = async (name, args) => {
      const result = await client.callTool({ name, arguments: args });
      expect(!result.isError, `${name}: ${JSON.stringify(result).slice(0, 300)}`);
      return result.structuredContent;
    };
    const page = await call("search_terms", { q: "ordinateur", limit: 100 });
    expect(page.results[0].entry_id === "rcha-it-000988", "search_terms: first result");
    expect(page.limit === (withKey ? 100 : 20), `search_terms: limit ${page.limit}`);
    const entry = await call("get_term", { id: "rcha-it-000988" });
    expect(entry.headword_kin === "Mudasobwa", "get_term");
    const domains = await call("list_domains", {});
    expect(domains.domains.length > 0, "list_domains");
    const found = await call("translate_term", { term: "Computer" });
    expect(found.matches[0].headword_kin === "Mudasobwa", "translate_term");
    const none = await call("translate_term", { term: "ordina" });
    expect(none.matches.length === 0 && none.note.includes("search_terms"), "translate_term without a match");
    const version = client.getNegotiatedProtocolVersion();
    console.log(`${JSON.stringify(mode)}${withKey ? " (key)" : ""}: protocol ${version}, 4 tools called`);
  } finally {
    await client.close();
  }
}

try {
  for (const mode of ["auto", "legacy", { pin: "2026-07-28" }]) await run(mode, false);
  if (key) await run("auto", true);
  console.log("MCP OK");
} catch (error) {
  console.error(`FAIL: ${error instanceof Error ? error.stack : error}`);
  process.exit(1);
}
