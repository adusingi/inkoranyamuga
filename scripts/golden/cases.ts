// The search cases of the golden file (crates/ink-core/tests/golden/search.json).
// They are built from the dictionary in a fixed way, so a new run gives the
// same list.
import type { SearchOptions } from "../../src/lib/search";

export interface Case {
  q: string;
  options: SearchOptions;
}

export interface RawEntry {
  headword_kin: string;
  english_terms: string[];
  french_terms: string[];
}

// Every n-th element, from a fixed start.
function every<T>(items: T[], n: number, start = 0): T[] {
  return items.filter((_, i) => i >= start && (i - start) % n === 0);
}

// Typing errors: swap two letters, drop one, double one, change a vowel.
function typos(word: string, i: number): string {
  const chars = [...word];
  const at = Math.min(chars.length - 2, 1 + (i % Math.max(1, chars.length - 2)));
  if (chars.length < 4) return word + word[0];
  switch (i % 4) {
    case 0:
      [chars[at], chars[at + 1]] = [chars[at + 1], chars[at]];
      break;
    case 1:
      chars.splice(at, 1);
      break;
    case 2:
      chars.splice(at, 0, chars[at]);
      break;
    default:
      chars[at] = "aeiou".includes(chars[at]) ? "y" : "a";
  }
  return chars.join("");
}

const SPECIAL = [
  // one and two letters
  ...["a", "b", "e", "i", "k", "m", "n", "o", "r", "u", "w", "z", "A", "Z"],
  ...["ab", "ur", "ik", "ma", "web", "ip", "it", "de", "la", "AI", "Ai", "zz"],
  // accents and case
  ...["é", "É", "Été", "écran", "ECRAN", "Écran", "réseau", "RÉSEAU", "reseau"],
  ...["données", "donnees", "ordinateur", "œuvre", "oeuvre", "à", "À la", "ça"],
  ...["fenêtre", "fenetre", "système", "systeme", "clé", "cle", "accès", "naïve"],
  // apostrophes, quote marks and dashes
  ...["l’ordinateur", "l'ordinateur", "l‘ordinateur", "d’accès", "d'acces"],
  ...["by’itangazamakuru", "by'itangazamakuru", "ry’imari", "’", "'", "`", "´"],
  ...["e-mail", "email", "e–mail", "—", "co-design", "peer-to-peer"],
  // punctuation and symbols
  ...["!!!", "?", "...", "C++", "c#", "a.b", "(web)", "[ip]", "100%", "@", "#"],
  ...["3D", "2", "42", "x²", "5G", "Wi-Fi", "wifi", "TCP/IP", "tcp ip", "http://"],
  // white space and empty
  ...["", " ", "   ", "\t", "\n", "\u00a0", "  computer  ", "\u00a0computer"],
  ...["\ufeffcomputer", "\u2003network\u3000", "\u200bcomputer"],
  // other scripts and edge characters
  ...["İnternet", "\u212Aey", "STRASSE", "straße", "ﬁle", "Ⓐbc", "电脑", "компьютер"],
  ...["Σύστημα", "😀", "a😀b", "e\u0301cran", "\u0130", "ǅ"],
  // long queries
  "computer network security system software data",
  "Ikoranabuhanga rya mudasobwa n’itumanaho",
  "a".repeat(300),
];

// Cases with a query and no other option.
export function queryCases(raw: RawEntry[]): Case[] {
  const english = every(raw, 23).map((e) => e.english_terms[0]).filter(Boolean);
  const french = every(raw, 29, 3).map((e) => e.french_terms[0]).filter(Boolean);
  const kin = every(raw, 31, 5).map((e) => e.headword_kin);
  const kinWords = every(raw, 37, 7).map((e) => e.headword_kin.split(" ")[0]);
  const firstWords = every(raw, 41, 11).map((e) => (e.english_terms[0] ?? "").split(" ")[0]);
  const typoWords = [
    ...every(raw, 43, 2).map((e) => e.english_terms[0] ?? ""),
    ...every(raw, 47, 9).map((e) => e.headword_kin),
    ...every(raw, 53, 13).map((e) => e.french_terms[0] ?? ""),
  ].filter(Boolean);
  const queries = [
    ...english,
    ...french,
    ...kin,
    ...kinWords,
    ...firstWords,
    ...typoWords.map(typos),
    ...SPECIAL,
  ];
  return [...new Set(queries)].map((q) => ({ q, options: {} }));
}

// Letters, domains, pages and limits.
export function optionCases(domains: string[]): Case[] {
  const cases: Case[] = [];
  const letters = "ABCDEFGHIJKLMNOPQRSTUVWXYZ".split("");
  for (const letter of letters) cases.push({ q: "", options: { letter } });
  for (const letter of ["a", " b ", "ı", "ab", "é", "1", "", "ß"]) {
    cases.push({ q: "", options: { letter } });
  }
  cases.push({ q: "computer", options: { letter: "A" } });
  for (const [i, domain] of domains.entries()) {
    cases.push({ q: "", options: { domain } });
    cases.push({ q: "", options: { domain, letter: letters[i % 26] } });
    cases.push({ q: "", options: { domain, letter: "I", limit: 100 } });
    cases.push({ q: "data", options: { domain } });
    cases.push({ q: "ikoranabuhanga", options: { domain, limit: 100 } });
  }
  cases.push({ q: "", options: { domain: " Ubwenge buhangano " } });
  cases.push({ q: "", options: { domain: "ubwenge buhangano" } });
  cases.push({ q: "data", options: { domain: "Unknown domain" } });
  cases.push({ q: "data", options: { domain: "   " } });
  for (let page = 1; page <= 15; page++) cases.push({ q: "", options: { page, limit: 100 } });
  for (let page = 1; page <= 4; page++) {
    cases.push({ q: "a", options: { page, limit: 100 } });
    cases.push({ q: "ikoranabuhanga", options: { page, limit: 100 } });
    cases.push({ q: "network", options: { page, limit: 7 } });
  }
  cases.push({ q: "", options: { letter: "I", page: 3, limit: 50 } });
  for (const page of [0, -1, 70, 1000000000]) cases.push({ q: "", options: { page } });
  for (const limit of [0, -5, 1, 5, 99, 100, 101, 1000]) {
    cases.push({ q: "", options: { limit } });
    cases.push({ q: "system", options: { limit } });
  }
  return cases;
}
