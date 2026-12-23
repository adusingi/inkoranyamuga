---
type: Ticket
title: "17 — Complete definitions"
description: About 80 definitions stop at the end of a page of the book or run into the next entry; the parser reads the pages as one text, and each definition becomes the full text of the book.
x-wayfinder-type: task
x-wayfinder-status: resolved
x-wayfinder-blocked-by: ["14"]
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-23T22:40:28+09:00" }
---

# 17 — Complete definitions

The owner asked for this on 2026-12-23. A teaching agent gives the definition of the book. For about 80
entries it gives half a sentence, or a definition with the start of another entry in it.

## Cause

`pipeline/parse_entries.py` reads each page alone. The committed `data/dictionary.json` is exactly its
result. Two faults follow:

1. **Cut at the page end.** The rest of the definition is at the top of the next page and is lost.
   76 definitions do not end with a full stop, and most of them have this fault. Some cut definitions do
   end with a full stop, because a sentence ended at the page end (`rcha-it-000201`, `rcha-it-001028`).
2. **The next entry is in the definition.** The book has no full stop after some pronunciations
   ("Amaguru ya kamera (amaguru ya kamera) Eng: Tripod"), so the parser does not see a new entry. The
   definition then ends with the headword and the pronunciation of the next entry
   (`rcha-it-000038`, `rcha-it-000103`; about 14 to 20 entries).

## What to do

- The parser reads the pages as one text, without the page headers, the page numbers and the letters of
  the alphabet between them. A definition ends where the next entry of the book starts, also when that
  entry has no full stop after its pronunciation.
- Only `definition_kin` changes. The 1,356 entries, their order, `entry_id`, `source_page` and all other
  fields stay equal, byte by byte. Entry IDs are public addresses: they never move.
- The text is the text of the book. Do not write, complete, translate or correct a word. When the book
  itself has no full stop at the end, the definition has none.
- A check that runs in CI without the book: no definition ends with a headword and a pronunciation, and
  the definitions without a full stop at the end are a short list of known entries, each one checked
  against the book.
- A list of all changed definitions in the outcome: the entry, the kind of fault, the last words before
  and after.
- The recorded answers and examples that show a changed definition are made again, by their own commands.

## Not in this ticket

- **Entries that the parser lost.** The book has about 1,620 entries and the dictionary 1,356. Terms like
  "Chatbot", "Intranet" and "Cloud computing" are not on the site. The new parser sees them, so it reports
  their number and their list in `pipeline/build/`, but it does not add them. The owner decides.
- Wrong headwords (some entries have an English or French text as headword).

## Done when

- [x] Each changed definition is a piece of the book text, from the `SH:` of its entry to the start of the next
      entry (a check over all 1,356 entries, not only the changed ones)
- [x] All fields other than `definition_kin` are equal to before (a check against the old file)
- [x] The parser has tests for: a page end in a sentence, a page end after a full stop, an entry without the
      full stop, a letter of the alphabet and a page number between two parts, a definition with brackets
- [x] The search results and their order are the same as before
- [x] The list of the changed definitions and of the remaining ones without a full stop is in the outcome
- [x] The new data is on the preview and on the live site

## Outcome

Branch `fix/cut-definitions`. The data is published by RCHA; only the text of the book is used. The preview
and the live site are not done in this branch.

### The parser

`pipeline/parse_entries.py` is now six files of one responsibility each (`pipeline/README.md`). The old page
rule still gives the entries and every field except the definition, so the Entry IDs and the other fields do
not move. A new rule finds the start of each of the 1,625 entries of the book in the pages as one text (without
the title, the page numbers and the letters). It also finds the forms that the old rule missed: no full stop
after a pronunciation, `HI.` and `NK.` with a full stop, `ENG:`, `EnIg:` and `Engl:`, English terms without a
label (3 entries), a synonym without `HI:` (3 entries), and an entry without a headword (1). A definition ends at
the first of: the next label (an entry with two meanings keeps the first, as before) and the start of the next
entry. The body ends at the last page with the title of the book, so the back cover is not in a definition.

The parser reads the committed `data/dictionary.json` for the Entry IDs. It stops with an error when an entry of
that file is not found, when another field differs, or when an entry has no ID. The book has one entry twice
(`Nyiri amakuru`, page 209, two meanings): the two match in their order.

### Checks

- `verify_book.py` (with the book): all 1,356 definitions follow their `SH:` and end at the next label or entry;
  all other fields are equal to the old file. Result: 0 problems. On the old data it finds exactly the 60
  page-end cuts.
- `check_definitions.py` (CI, without the book): no label, no headword with pronunciation, and the definitions
  without a full stop are the 3 of `pipeline/open_definitions.json`. Result: 0 problems. On the old data it finds
  exactly the 19 definitions with the next entry inside.
- 33 Python tests on invented text (`pipeline/test_*.py`), in `npm run test:scripts` and so in CI and the gate.
- The search does not use the definition text, and `crates/ink-core/tests/golden.rs` passes unchanged: the search
  results and their order are the same.
- The gate (with its own ports): every line 0. fmt, clippy (also wasm32), audit, deny, actionlint, lint,
  config, scripts; Rust tests 302 passed, 0 failed; OKF conformant; e2e 74, agent 101 + A2A 25 + guide 60,
  accounts browser 145 and 88 passed; both deploy dry-runs.

### Changed definitions: 79

- **Page end: 60.** The rest of the definition was at the top of the next page. None of them ended with a full
  stop before. `rcha-it-000201` and `rcha-it-001028` are not cut: the next page starts with a new entry.
- **Next entry inside: 19.** The definition ended with the headword and the pronunciation of the next entry; the
  new definition stops before them. 14 of them had no full stop at the end, 5 had one.
- Of the 77 definitions without a full stop before, 74 are complete now; 3 remain (below).

| Entry | Fault | Last words before | Last words after |
| --- | --- | --- | --- |
| `rcha-it-000038` | next entry | … Amaguru ya kamera (amaguru ya kamera) | … imitangire ya serivisi ziboneka kuri murandasi. |
| `rcha-it-000046` | page end | … ku buryo ashobora gukoreshwa byoroshye mu | … no gukoresha porogaramu z’ubwenge bw’ubukorano (AI). |
| `rcha-it-000074` | page end | … cy’imbikamakuru ruziga, akaba ari ahantu hihariye | … urufunguzo rutangiza inzira y’iyaka rya mudasobwa. |
| `rcha-it-000083` | page end | Igikorwa cyo gufata | … mu buryo bw’impapuro cyangwa bwa dijitari. |
| `rcha-it-000103` | next entry | … rw’umutekano w’igihugu. Ibanga ry’amakuru (ibaanga ry’âmakurû) | … cyane yo mu rwego rw’umutekano w’igihugu. |
| `rcha-it-000142` | page end | Tekiniki yo | … bitatu ari byo tandukaniro, icyama n’ikosa. |
| `rcha-it-000154` | page end | Uburyo | … dosiye no ku bwiza bw’imigaragarire y’ifoto. |
| `rcha-it-000165` | page end | Uburyo bukoresha ikoranabuhanga cyangwa murandasi | … bakiriya ku giti cyabo (abakiriya b'ubucuruzi). |
| `rcha-it-000206` | next entry | … Igerageza rya porogaramu (igerageza ryaa porogaraâmu) | … kurinda ibanga, ubusugire no kuboneka kw’inzungano. |
| `rcha-it-000215` | page end | … amakuru aciye mu nzira koranabuhanga kikayabika, | … zigezweho, televiziyo koranabuhanga cyangwa inyakirabutumwa koranabuhanga. |
| `rcha-it-000231` | page end | Ubwinshi bw’amakuru yoherezwa | … ni myanya nkoranabuhanga runaka mu isogonda. |
| `rcha-it-000248` | page end | Hakoreshejwe isesengura ry’amakuru, hashakwa umubare w’imyanya | … agize ukwiyumvisha amakuru ava ku isoko. |
| `rcha-it-000268` | page end | Uburyo | … ishobora gusoma, guhindura, no gushakisha byoroshye. |
| `rcha-it-000270` | next entry | … Ihinduramiterere ya sisitemu (ihîinduramîteêrere ya siisiteêmu) | … ibashe gukoreshwa neza muri porogaramu runaka. |
| `rcha-it-000279` | page end | Ijwi | … arivanga ntushobore kumva buri jwi ryihariye. |
| `rcha-it-000293` | page end | … kurihiraho ibicuruzwa gitangwa n’ikigo cy’ubucuruzi, kigahabwa | … kugira ngo bashobore kuriha ibikenerwa by’umwuga. |
| `rcha-it-000298` | page end | Ikarita tubona | … uyikoresha aherereye ndetse n'aho ashaka kujya. |
| `rcha-it-000303` | next entry | … Ikigohe cya kamera (ikigôhe cyaa kamera) | … iz’abantu ku giti cyabo cyangwa ibigo. |
| `rcha-it-000307` | page end | Urukomatane rw’amabwiriza | … rurimi rusomwa na mudasomwa (ururimi shingiro). |
| `rcha-it-000313` | page end | Icyiciro cy’ihuzanzira rya telefoni, ritanga | … n’amajwi ya telefoni yumvikana neza kurushaho. |
| `rcha-it-000318` | page end | … ijyana nako, bityo urujya n’uruza rukagabwamo | … bikongera ubwirinzi no koroshya icungwa ryabyo. |
| `rcha-it-000371` | next entry | … cyangwa kukireka. Imbonezamirimo nyamakuru (imbonezamirimo nyamâkurû) | … harimo gutanga raporo, guhagarika cyangwa kukireka. |
| `rcha-it-000372` | page end | … igizwe n’ibikoresho, inkoranabuhanga, n’ibikorwa byunganira byakorewe | … hakoreshwe amakuru, bikabamo inyinjizamakuru, inshobozamakuru n’insohoramakuru. |
| `rcha-it-000384` | page end | Uburyo bwo | … amakuru ajyanye n’amakonti yabo hifashishijwe imeri. |
| `rcha-it-000393` | page end | … uburyo bwo kwerekana imibare hamwe n’ibice | … imibare nyayo mu ihangarurimi rwa mudasobwa. |
| `rcha-it-000416` | page end | Mudasobwa cyangwa ikindi gikoresho | … mu gushyira kabusheni ku ruhererekane rw’amashusho. |
| `rcha-it-000433` | page end | … uba atari koranabuhanga ugomba guhindurwamo amakuru | … ishobore kuwusoma, bikaba hifashishijwe impinduramakuru koranabuhanga. |
| `rcha-it-000450` | next entry | … nka mudasobwa na telefoni. Indanangizi (indânaangizi) | … mu bikoresho nka mudasobwa na telefoni. |
| `rcha-it-000460` | page end | Ibintu bitandukanye | … mu ihuzanzira no mu nkoranabuhanga nkoreshwa. |
| `rcha-it-000511` | next entry | … amamenyesha ava kuri porogaramu. Ingenzuramikorere (igêenzuuramîkorêre) | … no kwerekana amamenyesha ava kuri porogaramu. |
| `rcha-it-000517` | next entry | … ibintu byinshi. Ingenzuzi y’amashusho (ingeenzuuzi y’âmashusho) | … ngo bucunge kandi bugenzure ibintu byinshi. |
| `rcha-it-000518` | page end | … ku buryo bw’iyakure kandi bwihuse ndetse | … cyangwa kujya ku cyicaro cya banki. |
| `rcha-it-000537` | page end | … kandi bwizewe ikagira umumaro wo gutuma | … ugakorana n’umuntu ku mishanga mutari kumwe. |
| `rcha-it-000544` | next entry | … Inkoranabuhanga nzira nyamamaza (inkôranabûhaânga ihêrekejwe n’îiyâmamaza) | … muri murandasi nk’indindamudasobwa, inshakishamakuru n’insomamakuru y’amashusho. |
| `rcha-it-000557` | page end | Porogaramu ya | … bimwe na bimwe, ku yindi porogaramu. |
| `rcha-it-000570` | page end | Ibwiriza ryatanzwe ryo kohereza | … ryo kwishyura ryatanzwe mu nyandiko ikoranabuhanga. |
| `rcha-it-000583` | page end | Inkoranabuhanga ikora inzira nyamibare hifashishijwe | … hagamijwe isesengura mbarurishamibare, nyareme na nteganya. |
| `rcha-it-000589` | page end | … amafishiye y’amajwi n’amashusho koranabuhanga bivuye ku | … imbikamakuru ruziga cyangwa ibibonerwaho kuri murandasi. |
| `rcha-it-000609` | next entry | … insinga na telefoni zigendanwa. Intemberezi inteemberezi). | … y'itumanaho ridafite insinga na telefoni zigendanwa. |
| `rcha-it-000620` | next entry | … mu gukumira udushashi tw’urumuri. Intunganyamajwi (Intûungaanyamâjwi) | … rw’imirasire yoroheje mu gukumira udushashi tw’urumuri. |
| `rcha-it-000622` | page end | … bwa kinyamwuga haba mu gukora amafirimi, | … Adobe Peremire Poro (Adobe Premire Pro). |
| `rcha-it-000642` | page end | Amabwiriza ashyirwaho n’utanga | … koranabuhanga agaragaza uburyo icyo cyemezo gitangwa. |
| `rcha-it-000658` | page end | Igikoresho kigenzura imiyego | … ku irebero, kikagenzura imiyego y’akanyerezo ngaragazahantu. |
| `rcha-it-000671` | page end | Inkoranabuhanga yihariye ya | … umugozi wayo, fulashi cyangwa urwinjiriro rwayo. |
| `rcha-it-000682` | page end | Uruhurirane rw’amategeko rutuma haboneka amakuru | … nkoranabuhanga no ku miterere rusange y’urwungano. |
| `rcha-it-000684` | next entry | … interuro nke za mbere. Inyumvisho (inyûmviisho) | … y'inyandiko cyangwa interuro nke za mbere. |
| `rcha-it-000693` | page end | … sisitemu ahurije hamwe, bikaba ibiyigize bigufasha | … hamwe cyangwa mu rundi rusobe rwihariye. |
| `rcha-it-000702` | page end | Imiterere | … anyuze ku mazina bimenyetso muri gahunda. |
| `rcha-it-000728` | page end | … kugira ngo twirinde itangazwa, ihindurwa, n’iyangizwa | … bibaye ku bw’impanuka kandi nta burenganzira. |
| `rcha-it-000735` | page end | Igikoresho mbaragihe cyifashisha ibuye ry’isarabwayi | … kiyiha imiraba nyamujyo ku buryo bw’amashusho. |
| `rcha-it-000779` | page end | … (mudasobwa remezo cyangwa mugabuzi), kikaba ari | … akenshi ntikibagifite ububasha bwo gusesengura amakuru. |
| `rcha-it-000792` | page end | … yo kuri videwo, ibyuma bya mudasobwa | … zishakisha, n’izindi serivisi zo ku murongo. |
| `rcha-it-000798` | page end | Igikorwa cyo gufungura ingingo | … ukagaragaza amafishiye mu nshakisha ya Windows. |
| `rcha-it-000808` | page end | … ayega, bishingiye ku gushyira mu matsinda | … ngero z’iyiga hakoreshejwe ibona rya mudasobwa. |
| `rcha-it-000814` | page end | … bikunze guterwa no kuzura k’umuyoboro, ikibazo | … ikibazo cyangwa amakosa mu kohereza amakuru. |
| `rcha-it-000830` | next entry | … ibyinjira mu mbuga zabo. Itangazamashusho (itaangaazamashusho). | … bagombye kugenzura ibyinjira mu mbuga zabo. |
| `rcha-it-000833` | page end | Ibwiriza ryihariye rihabwa | … ngo hakorwe umurimo cyangwa igikorwa runaka. |
| `rcha-it-000845` | page end | Imbonezamibare yifashishwa mu gufasha mudasobwa kwigiraho, | … ari ukuri n’urundi ko atari ukuri. |
| `rcha-it-000855` | page end | Inyangingo ya | … cyangwa impera y’icyiciro mu itumanaho koranabuhanga. |
| `rcha-it-000870` | page end | … kwakira amashusho avuye ahantu hatandukanye hakoreshejwe | … abikwe, atunganywe cyangwa asesengurwe na mudasobwa. |
| `rcha-it-000876` | page end | Uburyo | … yifashishije ikoranabuhanga akabyohereza kuri farumasi imwegereye. |
| `rcha-it-000933` | next entry | … koranabuhanga bwikoresha. Kubika mu(ri) (kubîika mu(rî)). | … no kubigenzura hifashishijwe uburyo koranabuhanga bwikoresha. |
| `rcha-it-000944` | page end | Kumva, gufata | … amajwi, mu gihe ikiganiro kiri gukorwa. |
| `rcha-it-000990` | page end | Igikoresho cy’ikoranabuhanga cya mudasobwa kibona | … ihabwa amakuru yo ku ihuzanzira koranabuhanga. |
| `rcha-it-001043` | next entry | … Porogaramu ya Kitikonegiti (porogaraâmu ya kitîkonegîti) | … buryo bw’amapaji yihariye bita amafoto ntayega. |
| `rcha-it-001049` | page end | … cyangwa amajwi n’amashusho ku gice cy’abantu | … cyangwa ku ngeri runaka za serivisi. |
| `rcha-it-001076` | page end | … gito hagakoreshwa mu kugabanya ubucucike bw’amakuru | … iyoherezwa rigenda neza kandi nta kirogoya. |
| `rcha-it-001109` | page end | … mu isogonda cyangwa jigabayiti mu isogonda, | … ni ko hashobora gutambuka amakuru menshi. |
| `rcha-it-001116` | next entry | … y'abantu babiri. Ubutumwa koranabuhanga (ubutumwâ kôranabûhaânga) | … kwakira ubutumwa bwanditse hagati y'abantu babiri. |
| `rcha-it-001121` | page end | Ikoranabuhanga ryifashishwa mu gusuzuma, kuvura | … zitandukanye hagamijwe kuzamura ubuzima bwiza bw’abantu. |
| `rcha-it-001132` | page end | … dusobanura ko ifoto iba igaragara neza | … kurusha iyo utunyangingo foto ari duto. |
| `rcha-it-001144` | page end | Akabazo ka | … kandi bikaba bikemuka ari uko izimijwe. |
| `rcha-it-001214` | page end | Igice cy’ihuzanzira ryagutse, | … n’umubare kandi kigakora mu buryo bwigenga. |
| `rcha-it-001223` | next entry | … Umuzindaro (umuziindaaro) Loud speaker; multimedia speaker. | … umuziki hifashishijwe mudasobwa, porogaramu n’ibikoresho koranabuhanga. |
| `rcha-it-001244` | next entry | … zikagitandukanya n’ikindi. Urubuga 2.0 (urubûga 2.0). | … ihinduka ry’ingirangingo foto z’ikintu zikagitandukanya n’ikindi. |
| `rcha-it-001252` | page end | Urubuga nkoranyambaga | … Abarukoresha bashobora kuruhuriraho mu itsinda ryarwo. |
| `rcha-it-001275` | page end | Inyandiko iteguye nk'ibaruwa | … gihe ari inyandiko ishobora koherezwa kenshi. |
| `rcha-it-001304` | page end | Igikoresho cyo kwinjizamo kigufasha kwinjiza | … telefoni igendanwa cyangwa tabuleti ukanze utubuto. |
| `rcha-it-001352` | page end | Inkoranabuhanga yangiza ihenda | … isanzwe ikabereka ibinyuranye n’ibyo igiye gukora. |

### Definitions without a full stop: 3

Each one was read in the book. The book itself has no full stop there, so the definition has none.

| Entry | End | In the book |
| --- | --- | --- |
| `rcha-it-000339` | … hakoreshejwe insimburabikorwa | Page 67 ends here; page 68 starts with the next entry |
| `rcha-it-000387` | … itange ishusho koranabuhanga | No full stop; the next entry starts on the next line |
| `rcha-it-000630` | … mu magambo, umuziki,… | The definition ends with a comma and an ellipsis |

### Recorded answers

- `crates/ink-worker/tests/recorded/production.json` (old site): only the definitions of 22 changed entries in
  16 recorded answers, 39 places: `rcha-it-000046`, `000074`, `000083`, `000103`, `000142`, `000165`, `000293`,
  `000303`, `000307`, `000313`, `000318`, `000372`, `000518`, `000557`, `000609`, `000620`, `000702`, `000779`,
  `000830`, `000833`, `000990`, `001352`.
- `crates/ink-core/tests/golden/search.json` has no definitions: no change.
- The guide: `GUIDE_RECORD=1 cargo test -p ink-worker --lib guide::source` changed one answer, the definition
  of `rcha-it-001214`.

### Entries that the old rule lost

269 entries of the book are not in the data (1,625 in the book, 1,356 in the data). The parser writes their list,
with page, headword and first English term, to `pipeline/build/lost_entries.json`. Among them: `Insubizabutumwa
y’ubwenge buhangano` (Chatbot), `Umuyoboro mwihariko` (Intranet), and an entry without a headword on page 204
(Proxy server). They are not added: the owner decides.

### Not sure

- `rcha-it-001132` has `????` in the text of the book extract, in the middle of the definition. The word is
  not guessed; the text stays as the extract gives it.
- When a definition has no full stop at its end, the new rule finds the next headword by the words of its
  pronunciation. This applies to 2 committed entries (`rcha-it-000339`, `rcha-it-000387`); I read both in the
  book.
- `pdftotext` joins the lines of a page with a space, as before, so a word that the book breaks with a hyphen at
  the end of a line keeps a space after the hyphen. This is not new and not changed here.
- Two definitions have a tone mark inside a word (`mudasâobwa` in `rcha-it-000131`, `fayîlo` in
  `rcha-it-001067`). This is the text of the book.

### Release (CTO, 2026-12-23)

Live since 22:38 (Asia/Tokyo), version `77d4e1ed`, commit `5ecc543`, data version `0044849a63d6ba4e` (177 rows
written). CTO review: each of the 79 changed definitions compared with the book text by a separate script;
all 79 are on their entry pages, on the preview and on the live site. The "????" in `rcha-it-001132` is
printed in the book itself (page 221 of the book), so it stays.
