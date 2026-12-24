---
type: Ticket
title: "21 — Main terms without the fill dashes of the book"
description: Five main terms have the fill dashes of the book; the dictionary shows the term without them, as the pronunciation of the book does.
x-wayfinder-type: task
x-wayfinder-status: claimed
x-wayfinder-blocked-by: ["18"]
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-24T17:34:14+09:00" }
---

# 21 — Main terms without the fill dashes of the book

Ticket 18 kept five headwords as the book prints them, with dashes that fill the line. The CTO recommended to remove
them; on 2026-12-24 the owner said "finish everything". The live release needs a yes.

**The rule comes from the book:** the pronunciation of each has a space where the middle dashes are, and nothing at the
end.

| Entry | Now | Pronunciation in the book | New headword |
| --- | --- | --- | --- |
| 000120 | Ibiro—koranabuhanga-- | ibiro kôranabûhaânga | Ibiro koranabuhanga |
| 001010 | Musomambikamakuru---ruziga | musomambîikamâkurû ruzîga | Musomambikamakuru ruziga |
| 001406 | Ihuzamiraba---mbonezamunyaruko------ | ihûuzamirâba mbônezamûnyaruko | Ihuzamiraba mbonezamunyaruko |
| 001407 | Ihuzamiyoboro---y’itumanaho | ihuuzamiyoboro y’îitûmanahô | Ihuzamiyoboro y’itumanaho |
| 001604 | Ururimi----nyubakankoranabuhanga---- | ururîmi nyûbakankôranabûhaânga | Ururimi nyubakankoranabuhanga |

## Done when

- [ ] The pipeline makes these five headwords by a rule, and a check fails when a headword has fill dashes or when its
      words are not those of its pronunciation for these entries
- [ ] No other field and no Entry ID changes; a normal hyphen inside a word stays
- [ ] A search for the old text, copied with its dashes, still finds the entry
- [ ] The order of the letters and the sitemap are right; the live Worker reads the new seed
- [ ] All checks pass; preview; live after a yes of the owner
