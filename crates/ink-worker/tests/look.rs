//! One look (ticket 12): no theme code, no colour of the old look and no
//! gradient in the style sheets, scripts, templates and mails; the colours
//! are the tokens of `tokens.css`, which no other style sheet replaces.

use std::fs;
use std::path::{Path, PathBuf};

const ROOT: &str = env!("CARGO_MANIFEST_DIR");

/// Every file under `dir` whose name ends with one of `ends`.
fn files(dir: &Path, ends: &[&str], out: &mut Vec<PathBuf>) {
    let entries = fs::read_dir(dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display()));
    for entry in entries {
        let path = entry.unwrap_or_else(|e| panic!("{e}")).path();
        if path.is_dir() {
            files(&path, ends, out);
        } else if ends.iter().any(|end| path.to_string_lossy().ends_with(end)) {
            out.push(path);
        }
    }
}

/// The text of the style sheets, scripts, templates and Rust sources.
fn sources() -> Vec<(PathBuf, String)> {
    let mut paths = Vec::new();
    for dir in ["public/assets", "templates", "src"] {
        files(
            &Path::new(ROOT).join(dir),
            &[".css", ".js", ".html", ".rs"],
            &mut paths,
        );
    }
    paths
        .into_iter()
        .map(|p| {
            let text = fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
            (p, text)
        })
        .collect()
}

/// Every `#rgb` or `#rrggbb` of `text`, in lower case.
fn hex_colours(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for (at, _) in text.match_indices('#') {
        let digits: String = text[at + 1..]
            .chars()
            .take_while(char::is_ascii_hexdigit)
            .collect();
        if digits.len() == 3 || digits.len() == 6 {
            out.push(format!("#{}", digits.to_lowercase()));
        }
    }
    out
}

/// The colours of the old look: its green, its light green and its dark
/// ground.
const OLD: [&str; 3] = ["#22c55e", "#4ade80", "#0f172a"];

#[test]
fn no_theme_code_no_old_colour_and_no_gradient_is_left() {
    let mut found = Vec::new();
    for (path, text) in sources() {
        let name = path
            .strip_prefix(ROOT)
            .unwrap_or(&path)
            .display()
            .to_string();
        let lower = text.to_lowercase();
        for word in ["data-theme", "theme", "gradient"] {
            if lower.contains(word) {
                found.push(format!("{name}: {word}"));
            }
        }
        for hex in hex_colours(&text) {
            if OLD.contains(&hex.as_str()) {
                found.push(format!("{name}: {hex}"));
            }
        }
    }
    let accent = format!(
        "#{}",
        ink_worker::account::settings::EMAIL_ACCENT.to_lowercase()
    );
    if OLD.contains(&accent.as_str()) {
        found.push(format!("EMAIL_ACCENT {accent}"));
    }
    assert!(found.is_empty(), "{}", found.join("\n"));
}

#[test]
fn only_tokens_css_names_colours() {
    let mut sheets = Vec::new();
    files(
        &Path::new(ROOT).join("public/assets/css"),
        &[".css"],
        &mut sheets,
    );
    assert!(sheets.len() > 1);
    for path in sheets.iter().filter(|p| !p.ends_with("tokens.css")) {
        let css = fs::read_to_string(path).unwrap_or_else(|e| panic!("{e}"));
        let colours = hex_colours(&css);
        assert!(colours.is_empty(), "{}: {colours:?}", path.display());
        for word in ["rgb(", "rgba(", "hsl(", "color-mix("] {
            assert!(!css.contains(word), "{}: {word}", path.display());
        }
    }
}
