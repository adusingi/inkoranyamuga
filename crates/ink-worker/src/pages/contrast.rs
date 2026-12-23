//! Test only: both colour sets of `tokens.css` meet WCAG AA. Text colours
//! reach 4.5:1 on the grounds where the pages show them; the border of a
//! field (`--line-field`) and the focus border (`--accent`) reach 3:1
//! (WCAG 1.4.11).

use std::collections::HashMap;

const CSS: &str = include_str!("../../public/assets/css/tokens.css");

/// The white page: text token, the grounds it is read on. `wash` is the
/// selected result and the entry column; `accent` is a filled button.
const PAGE_TEXT: &[(&str, &[&str])] = &[
    ("foreground", &["background", "panel", "wash"]),
    ("muted", &["background", "panel", "wash"]),
    ("muted-soft", &["background", "panel", "wash"]),
    ("accent", &["background", "panel", "wash"]),
    ("bad", &["background", "panel", "wash"]),
    ("background", &["accent", "accent-hover"]),
];

/// The band (header, search band): the same, and the white button
/// with text in the main colour ("Get API Key"; `muted` is its hover).
const BAND_TEXT: &[(&str, &[&str])] = &[
    ("foreground", &["background", "panel"]),
    ("muted", &["background", "panel"]),
    ("muted-soft", &["background", "panel"]),
    ("accent", &["background", "panel"]),
    ("background", &["foreground", "muted"]),
];

/// Borders that must reach 3:1 on the white page.
const PAGE_BORDERS: &[(&str, &[&str])] = &[
    ("line-field", &["background", "panel", "wash"]),
    ("accent", &["background", "panel", "wash"]),
];

pub(crate) type Rgb = [f64; 3];

/// `#rrggbb`, or `rgba(r, g, b, a)` laid over `under`.
pub(crate) fn colour(value: &str, under: Option<Rgb>) -> Option<Rgb> {
    if let Some(hex) = value.strip_prefix('#') {
        let n = u32::from_str_radix(hex, 16).ok()?;
        return Some([
            (n >> 16) as f64,
            ((n >> 8) & 0xff) as f64,
            (n & 0xff) as f64,
        ]);
    }
    let inner = value.strip_prefix("rgba(")?.strip_suffix(')')?;
    let parts: Vec<f64> = inner
        .split(',')
        .map(|p| p.trim().parse().ok())
        .collect::<Option<_>>()?;
    let (alpha, under) = (parts[3], under?);
    Some([0, 1, 2].map(|i| parts[i] * alpha + under[i] * (1.0 - alpha)))
}

fn luminance(c: Rgb) -> f64 {
    let ch = |x: f64| {
        let x = x / 255.0;
        if x <= 0.039_28 {
            x / 12.92
        } else {
            ((x + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * ch(c[0]) + 0.7152 * ch(c[1]) + 0.0722 * ch(c[2])
}

pub(crate) fn ratio(a: Rgb, b: Rgb) -> f64 {
    let (la, lb) = (luminance(a), luminance(b));
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

/// The custom properties of the rules whose selector list has `name`, in
/// file order; the band starts from the page, as in the browser.
fn properties(names: &[&str]) -> HashMap<&'static str, &'static str> {
    let mut out = HashMap::new();
    for rule in CSS.split('}') {
        let Some((selector, body)) = rule.split_once('{') else {
            continue;
        };
        let selector = selector.rsplit("*/").next().unwrap_or(selector);
        if !selector.split(',').any(|s| names.contains(&s.trim())) {
            continue;
        }
        for line in body.split(';') {
            if let Some((key, value)) = line
                .trim()
                .strip_prefix("--")
                .and_then(|l| l.split_once(':'))
            {
                out.insert(key.trim(), value.trim());
            }
        }
    }
    out
}

/// The failures of one set against its pairs and their minimum.
fn failures(set: &str, names: &[&str], pairs: &[(&str, &[&str])], min: f64) -> Vec<String> {
    let p = properties(names);
    let get = |k: &str| {
        p.get(k)
            .and_then(|v| colour(v, None))
            .unwrap_or_else(|| panic!("{set}: --{k} is missing or not #rrggbb"))
    };
    let mut out = Vec::new();
    for (fg, grounds) in pairs {
        for bg in *grounds {
            let r = ratio(get(fg), get(bg));
            if r < min {
                out.push(format!(
                    "{set}: --{fg} on --{bg} is {r:.2}:1, needs {min}:1"
                ));
            }
        }
    }
    out
}

#[test]
fn both_colour_sets_meet_wcag_aa() {
    let mut all = failures("page", &[":root"], PAGE_TEXT, 4.5);
    all.extend(failures("page", &[":root"], PAGE_BORDERS, 3.0));
    all.extend(failures("band", &[":root", ".band"], BAND_TEXT, 4.5));
    assert!(all.is_empty(), "{}", all.join("\n"));
}

#[test]
fn the_search_field_in_the_band_takes_the_page_colours_again() {
    assert!(CSS.contains(":root, .on-page {"));
    let band = properties(&[".band"]);
    for token in [
        "background",
        "panel",
        "foreground",
        "muted",
        "muted-soft",
        "accent",
    ] {
        assert!(band.contains_key(token), "the band has no --{token}");
    }
}

#[test]
fn the_ratio_matches_known_values() {
    let (black, white) = ([0.0; 3], [255.0; 3]);
    assert!((ratio(black, white) - 21.0).abs() < 1e-9);
    // #767676 on white is the classic 4.54:1.
    let grey = colour("#767676", None).unwrap_or_else(|| panic!("hex"));
    assert!((ratio(grey, white) - 4.54).abs() < 0.01);
}
