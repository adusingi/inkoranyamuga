// The official A2A JavaScript SDK against the Worker: the client, made
// from the origin only, reads the agent card, finds /a2a and calls all
// seven tools, without a key and with one. Then a text message, an
// unknown skill, GetTask and a wrong version get an error or an answer
// that the SDK reads.
//
//   node a2a_client.mjs http://127.0.0.1:8791 [key]
import { ClientFactory, ClientFactoryOptions, JsonRpcTransportFactory, DefaultAgentCardResolver } from "@a2a-js/sdk/client";

const base = (process.argv[2] ?? "http://127.0.0.1:8791").replace(/\/+$/, "");
const key = process.argv[3];
const TOOLS = ["check_translation", "find_terms", "get_term", "list_domains", "search_terms", "suggest_terms", "translate_term"];
const TEXT = "Enter your password to open the file.";
const seen = [];

function expect(condition, message) {
  if (!condition) throw new Error(message);
}

// A client of the SDK whose requests get `headers` (a key, or a wrong
// version) and whose answers are counted by path.
async function client(headers = {}) {
  const fetchImpl = async (input, init = {}) => {
    const merged = new Headers(init.headers);
    for (const [name, value] of Object.entries(headers)) merged.set(name, value);
    const res = await fetch(input, { ...init, headers: merged });
    seen.push(new URL(input instanceof Request ? input.url : String(input)).pathname);
    return res;
  };
  const options = ClientFactoryOptions.createFrom(ClientFactoryOptions.default, {
    transports: [new JsonRpcTransportFactory({ fetchImpl })],
    cardResolver: new DefaultAgentCardResolver({ fetchImpl }),
  });
  return new ClientFactory(options).createFromUrl(base);
}

function message(parts) {
  return { message: { messageId: "conformance", role: 1 /* ROLE_USER */, parts, contextId: "", taskId: "", metadata: undefined, extensions: [], referenceTaskIds: [] } };
}

function data(skill, input) {
  return [{ content: { $case: "data", value: { skill, input } }, metadata: undefined, filename: "", mediaType: "" }];
}

async function tool(c, skill, input) {
  const task = await c.sendMessage(message(data(skill, input)));
  expect(task.status?.state === 3 /* TASK_STATE_COMPLETED */, `${skill}: ${JSON.stringify(task).slice(0, 300)}`);
  return task.artifacts[0].parts[0].content.value;
}

async function refused(promise, what) {
  try {
    await promise;
  } catch (error) {
    return error;
  }
  throw new Error(`${what}: not refused`);
}

async function run() {
  const anonymous = await client();
  const page = await tool(anonymous, "search_terms", { q: "ordinateur", limit: 100 });
  expect(page.results[0].entry_id === "rcha-it-000988" && page.limit === 20, "search_terms");
  expect((await tool(anonymous, "get_term", { id: "rcha-it-000988" })).headword_kin === "Mudasobwa", "get_term");
  expect((await tool(anonymous, "list_domains", {})).domains.length > 0, "list_domains");
  expect((await tool(anonymous, "translate_term", { term: "Computer" })).matches[0].headword_kin === "Mudasobwa", "translate_term");
  const terms = await tool(anonymous, "find_terms", { text: TEXT });
  expect(terms.terms[0].entries[0].headword_kin === "Ijambo banga", "find_terms");
  const checked = await tool(anonymous, "check_translation", { source: TEXT, translation: "Andika ijambo banga." });
  expect(checked.terms[0].status === "used", "check_translation");
  const suggested = await tool(anonymous, "suggest_terms", { prefix: "pass", limit: 3 });
  expect(suggested.suggestions.some((s) => s.headword_kin === "Ijambo banga"), "suggest_terms");

  const text = [{ content: { $case: "text", value: "What can you do?" }, metadata: undefined, filename: "", mediaType: "" }];
  const help = await anonymous.sendMessage(message(text));
  const helpText = help.parts?.[0]?.content?.value ?? "";
  expect(TOOLS.every((name) => helpText.includes(name)), `text: ${JSON.stringify(help).slice(0, 300)}`);
  const unknown = await refused(anonymous.sendMessage(message(data("nope", {}))), "unknown skill");
  expect(String(unknown.message).includes("translate_term"), `unknown skill: ${unknown}`);
  const noTask = await refused(anonymous.getTask({ id: "any", historyLength: undefined, tenant: "" }), "GetTask");
  expect(noTask.constructor.name.includes("TaskNotFound"), `GetTask: ${noTask.constructor.name}: ${noTask}`);
  const old = await client({ "A2A-Version": "0.3" });
  const version = await refused(old.sendMessage(message(data("list_domains", {}))), "wrong version");
  expect(version.constructor.name.includes("VersionNotSupported"), `version: ${version.constructor.name}: ${version}`);
  let calls = 11;
  if (key) {
    const keyed = await client({ authorization: `Bearer ${key}` });
    expect((await tool(keyed, "search_terms", { q: "ordinateur", limit: 100 })).limit === 100, "key: limit 100");
    calls += 1;
  }
  const a2a = seen.filter((path) => path === "/a2a").length;
  expect(a2a === calls, `${a2a} calls reached /a2a`);
  console.log(`A2A JS OK: the SDK client found ${base}/a2a in the card and sent ${a2a} requests: ${TOOLS.length} tools${key ? ", a key" : ""}, text, unknown skill, GetTask, wrong version`);
}

try {
  await run();
} catch (error) {
  console.error(`FAIL: ${error instanceof Error ? error.stack : error}`);
  process.exit(1);
}
