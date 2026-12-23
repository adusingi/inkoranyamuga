# /// script
# requires-python = ">=3.11"
# dependencies = ["utcp==1.2.0", "utcp-http==1.1.15"]
# ///
"""python-utcp against the Worker: the manual is a valid UtcpManual, and
the UTCP client calls all seven tools through its HTTP protocol.

    uv run scripts/conformance/utcp_client.py http://127.0.0.1:8791
"""

import asyncio
import json
import sys
import urllib.request

TOOLS = ["check_translation", "find_terms", "get_term", "list_domains", "search_terms", "suggest_terms", "translate_term"]


async def main(base):
    from utcp.data.utcp_manual import UtcpManual
    from utcp.utcp_client import UtcpClient

    with urllib.request.urlopen(f"{base}/utcp") as r:
        UtcpManual.model_validate(json.load(r))
    client = await UtcpClient.create(config={"manual_call_templates": [
        {"name": "glossary", "call_template_type": "http", "url": f"{base}/utcp", "http_method": "GET"}]})
    names = sorted(t.name.split(".", 1)[1] for t in await client.search_tools("", limit=50))
    assert names == TOOLS, names
    page = await client.call_tool("glossary.search_terms", {"q": "computer", "limit": 3})
    assert page["data"]["results"][0]["entry_id"] == "rcha-it-000988", page
    entry = await client.call_tool("glossary.get_term", {"id": "rcha-it-000988"})
    assert entry["data"]["headword_kin"] == "Mudasobwa", entry
    domains = await client.call_tool("glossary.list_domains", {})
    assert domains["data"]["domains"], domains
    found = await client.call_tool("glossary.translate_term", {"term": "ordinateur"})
    assert found["data"]["matches"][0]["headword_kin"] == "Mudasobwa", found
    text = "Enter your password to open the file."
    # A body tool takes its JSON body in the argument "body" (body_field).
    terms = await client.call_tool("glossary.find_terms", {"body": {"text": text}})
    assert terms["data"]["terms"][0]["entries"][0]["headword_kin"] == "Ijambo banga", terms
    checked = await client.call_tool("glossary.check_translation", {"body": {"source": text, "translation": "Andika ijambo banga."}})
    assert checked["data"]["terms"][0]["status"] == "used", checked
    suggested = await client.call_tool("glossary.suggest_terms", {"prefix": "pass", "limit": 3})
    assert any(s["headword_kin"] == "Ijambo banga" for s in suggested["data"]["suggestions"]), suggested
    print(f"UTCP OK: the manual is a valid UtcpManual; {len(TOOLS)} tools called")


asyncio.run(main(sys.argv[1] if len(sys.argv) > 1 else "http://127.0.0.1:8791"))
