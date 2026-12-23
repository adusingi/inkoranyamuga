# /// script
# requires-python = ">=3.11"
# dependencies = ["a2a-sdk==1.4.1"]
# ///
"""The official A2A Python SDK against the Worker: the agent card parses as
the protobuf `AgentCard` of the SDK (unknown fields refused), and the
client of the SDK, made from the origin only, finds /a2a in the card and
calls all seven tools, without a key and with one. Then a text message,
an unknown skill, GetTask and a wrong version get the error that the SDK
expects.

    uv run scripts/conformance/a2a_client.py http://127.0.0.1:8791 [key]
"""

import asyncio
import json
import sys
import urllib.request

TOOLS = ["check_translation", "find_terms", "get_term", "list_domains", "search_terms", "suggest_terms", "translate_term"]
TEXT = "Enter your password to open the file."


def check_card(base):
    from a2a.types import AgentCard
    from google.protobuf import json_format

    # Cloudflare refuses the standard name of urllib (error 1010).
    req = urllib.request.Request(f"{base}/.well-known/agent-card.json", headers={"User-Agent": "a2a-conformance"})
    with urllib.request.urlopen(req) as r:
        card = json_format.ParseDict(json.load(r), AgentCard())  # refuses unknown fields
    assert sorted(s.id for s in card.skills) == TOOLS, card.skills
    urls = [i.url for i in card.supported_interfaces]
    assert urls == [f"{base}/a2a"], urls
    return card


async def calls(base, key):
    import httpx
    from a2a.client import ClientConfig, create_client
    from a2a.types import GetTaskRequest, Message, SendMessageRequest
    from a2a.utils.errors import InvalidParamsError, TaskNotFoundError, VersionNotSupportedError
    from google.protobuf import json_format

    seen = []

    async def keep(response):
        seen.append(response.request.url.path)

    async def client(headers=None):
        http = httpx.AsyncClient(headers=headers or {}, event_hooks={"response": [keep]})
        return await create_client(base, ClientConfig(httpx_client=http))

    async def send(c, parts):
        msg = json_format.ParseDict({"messageId": "conformance", "role": "ROLE_USER", "parts": parts}, Message())
        events = [e async for e in c.send_message(SendMessageRequest(message=msg))]
        assert len(events) == 1, events
        return json_format.MessageToDict(events[0])

    async def tool(c, skill, data):
        done = await send(c, [{"data": {"skill": skill, "input": data}}])
        assert done["task"]["status"]["state"] == "TASK_STATE_COMPLETED", done
        return done["task"]["artifacts"][0]["parts"][0]["data"]

    async def refused(c, parts, error):
        try:
            await send(c, parts)
        except error as e:
            return str(e)
        raise AssertionError(f"{parts}: not refused with {error.__name__}")

    anonymous = await client()
    page = await tool(anonymous, "search_terms", {"q": "ordinateur", "limit": 100})
    assert page["results"][0]["entry_id"] == "rcha-it-000988" and page["limit"] == 20, page
    assert (await tool(anonymous, "get_term", {"id": "rcha-it-000988"}))["headword_kin"] == "Mudasobwa"
    assert (await tool(anonymous, "list_domains", {}))["domains"]
    found = await tool(anonymous, "translate_term", {"term": "Computer"})
    assert found["matches"][0]["headword_kin"] == "Mudasobwa", found
    terms = await tool(anonymous, "find_terms", {"text": TEXT})
    assert terms["terms"][0]["entries"][0]["headword_kin"] == "Ijambo banga", terms
    checked = await tool(anonymous, "check_translation", {"source": TEXT, "translation": "Andika ijambo banga."})
    assert checked["terms"][0]["status"] == "used", checked
    suggested = await tool(anonymous, "suggest_terms", {"prefix": "pass", "limit": 3})
    assert any(s["headword_kin"] == "Ijambo banga" for s in suggested["suggestions"]), suggested
    help_ = await send(anonymous, [{"text": "What can you do?"}])
    assert all(name in help_["message"]["parts"][0]["text"] for name in TOOLS), help_
    assert "translate_term" in await refused(anonymous, [{"data": {"skill": "nope", "input": {}}}], InvalidParamsError)
    try:
        await anonymous.get_task(GetTaskRequest(id="any"))
        raise AssertionError("GetTask found a task")
    except TaskNotFoundError:
        pass
    old = await client({"A2A-Version": "0.3"})
    await refused(old, [{"data": {"skill": "list_domains", "input": {}}}], VersionNotSupportedError)
    clients = [anonymous, old]
    if key:
        keyed = await client({"Authorization": f"Bearer {key}"})
        clients.append(keyed)
        page = await tool(keyed, "search_terms", {"q": "ordinateur", "limit": 100})
        assert page["limit"] == 100, page
    for c in clients:
        await c.close()
    a2a = seen.count("/a2a")
    assert a2a == 11 + bool(key), f"{a2a} calls reached /a2a"
    return a2a


def main(base, key):
    card = check_card(base)
    n = asyncio.run(calls(base, key))
    print(f"A2A OK: the card is a valid AgentCard ({len(card.skills)} skills); the SDK client found {base}/a2a and sent {n} requests: {len(TOOLS)} tools{', a key' if key else ''}, text, unknown skill, GetTask, wrong version")


main(sys.argv[1].rstrip("/") if len(sys.argv) > 1 else "http://127.0.0.1:8791", sys.argv[2] if len(sys.argv) > 2 else None)
