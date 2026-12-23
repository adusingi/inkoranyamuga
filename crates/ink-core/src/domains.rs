//! Domain names: the raw strings of the PDF parse become 19 names, by the
//! rules of `scripts/seed.ts` (`normalizeQuotes`, `RAW_DOMAIN_MAP`). The
//! entries that the old parser lost (ticket 18) write three more forms of
//! two names; they are at the end of the map, so the 19 names and their ids
//! stay.

use crate::text::js_trim;

/// `RAW_DOMAIN_MAP` of `scripts/seed.ts`, in the same order, then the forms
/// of the entries that ticket 18 added.
const RAW_DOMAIN_MAP: [(&str, &str); 42] = [
    ("Ibikoresho bya mudasobwa.", "Ibikoresho bya mudasobwa"),
    (
        "Ibikoresho by’itangazamakuru.",
        "Ibikoresho by’itangazamakuru",
    ),
    (
        "Ikorabuhanga rya mudasobwa.",
        "Ikoranabuhanga rya mudasobwa",
    ),
    (
        "Ikoranabuhaga rya mudasobwa.",
        "Ikoranabuhanga rya mudasobwa",
    ),
    (
        "Ikoranabuhanaga rya mudasobwa.",
        "Ikoranabuhanga rya mudasobwa",
    ),
    (
        "Ikoranabuhanga koranabuhanga.",
        "Ikoranabuhanga rya mudasobwa",
    ),
    (
        "Ikoranabuhanga rya mudasobwa",
        "Ikoranabuhanga rya mudasobwa",
    ),
    (
        "Ikoranabuhanga rya mudasobwa.",
        "Ikoranabuhanga rya mudasobwa",
    ),
    (
        "Ikoranabuhanga rya mudasobwa. (Biotechnology, imaging ikoreshwa kwa mugaganga).",
        "Ikoranabuhanga rya mudasobwa",
    ),
    (
        "Ikoranabuhanga wa mudasobwa.",
        "Ikoranabuhanga rya mudasobwa",
    ),
    (
        "Ikorananabuhanga rya mudasobwa.",
        "Ikoranabuhanga rya mudasobwa",
    ),
    (
        "Inkoranabuhanga rya mudasobwa.",
        "Ikoranabuhanga rya mudasobwa",
    ),
    (
        "Ikoranabuhanga rya Murandasi.",
        "Ikoranabuhanga rya murandasi",
    ),
    (
        "Ikoranabuhanga rya murandasi.",
        "Ikoranabuhanga rya murandasi",
    ),
    (
        "koranabuhanga rya murandasi.",
        "Ikoranabuhanga rya murandasi",
    ),
    ("Ikoranabuhanga ndangamuntu", "Ikoranabuhanga ndangamuntu"),
    ("Ikoranabuhanga ndangamuntu.", "Ikoranabuhanga ndangamuntu"),
    (
        "Ikoranabuhanga ngaragazabimenyetso.",
        "Ikoranabuhanga ngaragazabimenyetso",
    ),
    (
        "Ikoranabuhanga rya ngaragazabimenyetso.",
        "Ikoranabuhanga ngaragazabimenyetso",
    ),
    ("Ikoranabuhanga ry’imari.", "Ikoranabuhanga ry’imari"),
    ("Ikoranabuhanga y’imari.", "Ikoranabuhanga ry’imari"),
    ("Ikoranabuhanga ry’amajwi", "Ikoranabuhanga ry’amajwi"),
    ("Ikoranabuhanga ry’amajwi.", "Ikoranabuhanga ry’amajwi"),
    ("Ikoranabuhanga ry’amashusho", "Ikoranabuhanga ry’amashusho"),
    (
        "Ikoranabuhanga ry’amashusho.",
        "Ikoranabuhanga ry’amashusho",
    ),
    ("Ikoranabuhanga ry’imiraba.", "Ikoranabuhanga ry’imiraba"),
    (
        "Ikoranabuhanga ry’itumanaho.",
        "Ikoranabuhanga ry’itumanaho",
    ),
    (
        "Imbonezanzira koranabuhanga.",
        "Imbonezanzira koranabuhanga",
    ),
    (
        "Isakazabumenyi koranabuhanga.",
        "Isakazabumenyi koranabuhanga",
    ),
    ("Isakazamakuru.", "Isakazamakuru"),
    (
        "Itangazabumenyi koranabuhanga.",
        "Itangazabumenyi koranabuhanga",
    ),
    ("Itumanaho koranabuhanga.", "Itumanaho koranabuhanga"),
    ("Ubwenge buhangano", "Ubwenge buhangano"),
    ("Ubwenge buhangano.", "Ubwenge buhangano"),
    ("Ubwenge bukorano.", "Ubwenge bukorano"),
    ("Urusobe Ntangazamakuru.", "Urusobe ntangazamakuru"),
    ("Urusobe ntagamakuru.", "Urusobe ntangazamakuru"),
    ("Urusobe ntangamakuru.", "Urusobe ntangazamakuru"),
    ("Urusobe ntangazamakuru.", "Urusobe ntangazamakuru"),
    ("Urusobe ntangamakuru", "Urusobe ntangazamakuru"),
    ("Ikoranabuhanga rya mudasi.", "Ikoranabuhanga rya mudasobwa"),
    (
        "Ikoranabuhanga rya mudasobwa (Biotechnology, imaging ikoreshwa kwa mugaganga).",
        "Ikoranabuhanga rya mudasobwa",
    ),
];

/// `normalizeQuotes` of `scripts/seed.ts`: the quote characters
/// `‘ ’ ‚ ‛ ` ´` become `’` (U+2019). The ASCII `'` stays.
fn normalize_quotes(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            '\u{2018}' | '\u{2019}' | '\u{201A}' | '\u{201B}' | '`' | '\u{B4}' => '\u{2019}',
            c => c,
        })
        .collect()
}

/// The domain name that `scripts/seed.ts` stores for a raw domain string.
pub(crate) fn normalize_domain(raw: &str) -> String {
    let quoted = normalize_quotes(raw);
    for (key, name) in RAW_DOMAIN_MAP {
        if normalize_quotes(key) == quoted {
            return name.to_owned();
        }
    }
    let without_dot = quoted.strip_suffix('.').unwrap_or(&quoted);
    js_trim(without_dot).to_owned()
}

/// Orders like JavaScript's default `Array.prototype.sort` on strings: by
/// UTF-16 code units.
pub(crate) fn js_sort(names: &mut [String]) {
    names.sort_by(|a, b| a.encode_utf16().cmp(b.encode_utf16()));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mapped_names_and_fallback() {
        assert_eq!(
            normalize_domain("Ikoranabuhanga y'imari."),
            "Ikoranabuhanga y'imari",
            "the ASCII apostrophe is not a key"
        );
        assert_eq!(
            normalize_domain("Ikoranabuhanga y‘imari."),
            "Ikoranabuhanga ry’imari"
        );
        assert_eq!(
            normalize_domain("Urusobe ntagamakuru."),
            "Urusobe ntangazamakuru"
        );
        assert_eq!(normalize_domain(" Gishya . "), "Gishya .");
        assert_eq!(normalize_domain(" Gishya ."), "Gishya");
        assert_eq!(normalize_domain("A.."), "A.");
    }

    #[test]
    fn sort_is_by_utf16_units() {
        // U+FF21 is before U+1F600 in code points, but after it in UTF-16
        // (the surrogate 0xD83D is smaller than 0xFF21).
        let mut names = vec![
            "\u{1F600}".to_owned(),
            "\u{FF21}".to_owned(),
            "B".to_owned(),
        ];
        js_sort(&mut names);
        assert_eq!(names, ["B", "\u{1F600}", "\u{FF21}"]);
    }
}
