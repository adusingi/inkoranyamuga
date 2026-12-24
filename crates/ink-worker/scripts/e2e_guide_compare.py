"""How scripts/e2e_guide.py compares an answer of a guide page with the
real output: `json` without the spaces between tokens, each `…` line of
the page standing for any part of the real answer (the rule of
src/pages/guide/cut.rs, `shown_in`); `text` as it is; `line` as one line
of the output.
"""


def squeeze(text):
    """JSON text without the white space outside strings."""
    out, in_string, escaped = [], False, False
    for c in text:
        if in_string:
            out.append(c)
            if escaped:
                escaped = False
            elif c == "\\":
                escaped = True
            elif c == '"':
                in_string = False
        elif c == '"':
            in_string = True
            out.append(c)
        elif not c.isspace():
            out.append(c)
    return "".join(out)


def json_shown_in(lines, real):
    """The rule of src/pages/guide/cut.rs (`shown_in`)."""
    full = squeeze(real)
    parts, part = [], []
    for line in lines:
        if line.strip() == "…":
            parts.append(squeeze("\n".join(part)))
            part = []
        else:
            part.append(line)
    parts.append(squeeze("\n".join(part)))
    if len(parts) == 1:
        return parts[0] == full
    if not (full.startswith(parts[0]) and full.endswith(parts[-1])):
        return False
    at = len(parts[0])
    for p in parts[1:-1]:
        found = full.find(p, at)
        if found < 0:
            return False
        at = found + len(p)
    return at <= len(full) - len(parts[-1])


def same(answer, out):
    lines = answer["lines"]
    if answer["kind"] == "json":
        return json_shown_in(lines, out)
    if answer["kind"] == "line":
        return lines[0] in out.splitlines()
    return "\n".join(lines) == out.rstrip("\n")
