//! How a box shows a long JSON answer: [`shorten`] leaves out lines and
//! marks each gap with one `…` line; [`shown_in`] is the rule with which
//! the tests (and `scripts/e2e_guide.py`) compare it with the real answer.

use super::boxes::Keep;

/// The field name of a pretty JSON line (`"name": …`), if it has one.
fn field(line: &str) -> Option<&str> {
    line.trim_start()
        .strip_prefix('"')
        .and_then(|rest| rest.split_once("\": "))
        .map(|(name, _)| name)
}

/// `pretty` without the lines that `keep` leaves out; each run of them is
/// one `…` line at the indent of its first line.
pub fn shorten(pretty: &str, keep: Keep) -> String {
    let lines: Vec<&str> = pretty.lines().collect();
    let mut out: Vec<String> = Vec::new();
    let mut gap: Option<usize> = None;
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i];
        let indent = line.len() - line.trim_start().len();
        let opens = line.ends_with('{') || line.ends_with('[');
        let mut skip = 1;
        let gone = match field(line) {
            Some(name) if opens => {
                if keep.drop.contains(&name) {
                    // Up to the line that closes it, at the same indent.
                    skip = lines[i + 1..]
                        .iter()
                        .position(|l| {
                            l.len() - l.trim_start().len() == indent
                                && l.trim_start().starts_with(['}', ']'])
                        })
                        .map_or(lines.len() - i, |p| p + 2);
                    true
                } else {
                    false
                }
            }
            Some(name) => !keep.fields.is_empty() && !keep.fields.contains(&name),
            None => false,
        };
        if gone {
            gap.get_or_insert(indent);
        } else {
            if let Some(at) = gap.take() {
                out.push(format!("{}…", " ".repeat(at)));
            }
            out.push(line.to_owned());
        }
        i += skip;
    }
    if let Some(at) = gap {
        out.push(format!("{}…", " ".repeat(at)));
    }
    out.join("\n")
}

/// JSON text without the white space outside strings.
#[cfg(test)]
pub fn squeeze(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let (mut in_string, mut escaped) = (false, false);
    for c in text.chars() {
        if in_string {
            out.push(c);
            match c {
                _ if escaped => escaped = false,
                '\\' => escaped = true,
                '"' => in_string = false,
                _ => {}
            }
        } else if c == '"' {
            in_string = true;
            out.push(c);
        } else if !c.is_whitespace() {
            out.push(c);
        }
    }
    out
}

/// Whether the shown JSON answer is `full` with parts left out: the parts
/// between the `…` lines come in `full` in order, the first at its start
/// and the last at its end. The rule of `scripts/e2e_guide.py`.
#[cfg(test)]
pub fn shown_in(shown: &str, full: &str) -> bool {
    let full = squeeze(full);
    let parts: Vec<String> = shown
        .split('\n')
        .collect::<Vec<_>>()
        .split(|l| l.trim() == "…")
        .map(|p| squeeze(&p.join("\n")))
        .collect();
    let (Some(first), Some(last)) = (parts.first(), parts.last()) else {
        return false;
    };
    if parts.len() == 1 {
        return *first == full;
    }
    if !full.starts_with(first.as_str()) || !full.ends_with(last.as_str()) {
        return false;
    }
    let mut at = first.len();
    for part in &parts[1..parts.len() - 1] {
        match full[at..].find(part.as_str()) {
            Some(p) => at += p + part.len(),
            None => return false,
        }
    }
    at <= full.len() - last.len()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pages::guide::boxes::{Answer, Kind};
    use crate::pages::pretty::pretty;

    const FULL: &str = r#"{"a":1,"b":{"c":"x y","d":[1, 2],"e":{"f":2}},"g":[{"h":1}]}"#;

    #[test]
    fn shorten_leaves_out_fields_and_trees_and_marks_each_gap() {
        let text = pretty(FULL);
        let kept = shorten(
            &text,
            Keep {
                fields: &["c", "h"],
                drop: &["e"],
            },
        );
        assert_eq!(
            kept,
            "{\n  …\n  \"b\": {\n    \"c\": \"x y\",\n    …\n  },\n  \"g\": [\n    {\n      \"h\": 1\n    }\n  ]\n}"
        );
        assert!(shown_in(&kept, FULL), "{kept}");
        assert_eq!(shorten(&text, Keep::default()), text);
        assert!(shown_in(&text, FULL));
        let answer = Answer {
            kind: Kind::Json,
            text: kept,
        };
        assert_eq!(answer.lines()[3], ("    ", "\"c\": \"x y\","));
        assert!(answer.is_cut());
    }

    #[test]
    fn the_rule_finds_a_wrong_value_and_a_wrong_order() {
        assert!(!shown_in("{\n  \"a\": 2,\n  …\n}", FULL));
        assert!(!shown_in("{\n  …\n  \"g\": 1\n  …\n  \"a\": 1\n}", FULL));
        assert!(!shown_in("{\"a\":1}", FULL));
        assert_eq!(squeeze("{ \"a b\" : [1, 2] }"), "{\"a b\":[1,2]}");
    }
}
