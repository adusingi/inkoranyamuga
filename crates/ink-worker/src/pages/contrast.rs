//! Test only: every theme of `themes.css` meets WCAG AA. Text colours reach
//! 4.5:1 on the grounds where the pages show them; the focus border of
//! fields (`--line-strong`) reaches 3:1 (WCAG 1.4.11).

use super::themes::THEMES;
use std::collections::HashMap;

const CSS: &str = include_str!("../../public/assets/css/themes.css");

/// Text token, the grounds it is read on.
const TEXT: &[(&str, &[&str])] = &[
    ("foreground", &["background", "panel", "panel-soft"]),
    ("muted", &["background", "panel", "panel-soft"]),
    ("muted-soft", &["background", "panel", "panel-soft"]),
    ("accent", &["background", "panel"]),
    ("accent-strong", &["background", "panel", "wash"]),
    ("chip-foreground", &["chip-background"]),
    ("ok", &["background", "panel", "panel-soft"]),
    ("bad", &["background", "panel", "panel-soft"]),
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

/// The custom properties that apply to one theme: `:root` first, then
/// every rule whose selector names the theme, in file order.
fn properties(id: &str) -> HashMap<&'static str, &'static str> {
    let name = format!("html[data-theme=\"{id}\"]");
    let mut out = HashMap::new();
    for rule in CSS.split('}') {
        let Some((selector, body)) = rule.split_once('{') else {
            continue;
        };
        let selector = selector.rsplit("*/").next().unwrap_or(selector);
        if !(selector.trim() == ":root" || selector.split(',').any(|s| s.trim() == name)) {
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

#[test]
fn every_theme_meets_wcag_aa() {
    let mut failures = Vec::new();
    for theme in THEMES {
        let p = properties(theme.id);
        let get = |k: &str| {
            p.get(k)
                .and_then(|v| colour(v, None))
                .unwrap_or_else(|| panic!("{}: --{k}", theme.id))
        };
        let wash = colour(p["accent-wash"], Some(get("background")))
            .unwrap_or_else(|| panic!("{}: --accent-wash", theme.id));
        let ground = |g: &str| if g == "wash" { wash } else { get(g) };
        let mut check = |fg: &str, bg: &str, min: f64| {
            let r = ratio(get(fg), ground(bg));
            if r < min {
                failures.push(format!(
                    "{}: --{fg} on --{bg} is {r:.2}:1, needs {min}:1",
                    theme.id
                ));
            }
        };
        for (text, grounds) in TEXT {
            for g in *grounds {
                check(text, g, 4.5);
            }
        }
        check("line-strong", "background", 3.0);
        check("line-strong", "panel", 3.0);
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn the_ratio_matches_known_values() {
    let (black, white) = ([0.0; 3], [255.0; 3]);
    assert!((ratio(black, white) - 21.0).abs() < 1e-9);
    // #767676 on white is the classic 4.54:1.
    let grey = colour("#767676", None).unwrap_or_else(|| panic!("hex"));
    assert!((ratio(grey, white) - 4.54).abs() < 0.01);
}
