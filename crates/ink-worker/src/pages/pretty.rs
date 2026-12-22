//! Indents compact JSON for the examples of the API pages, and keeps the
//! field order (a `serde_json::Value` would sort the fields). An array of
//! plain values stays on one line: `["Computer", "Ordinateur"]`.

/// The JSON text `compact` with two spaces per level. The input must be
/// valid JSON (the bodies of [`crate::body`] are).
pub fn pretty(compact: &str) -> String {
    let chars: Vec<char> = compact.chars().collect();
    let mut out = String::with_capacity(compact.len() * 2);
    let mut depth = 0usize;
    // For each open bracket: whether its contents stay on one line.
    let mut inline: Vec<bool> = Vec::new();
    let mut i = 0;
    let newline = |out: &mut String, depth: usize| {
        out.push('\n');
        out.push_str(&"  ".repeat(depth));
    };
    while i < chars.len() {
        let c = chars[i];
        match c {
            '"' => {
                let end = string_end(&chars, i);
                out.extend(&chars[i..end]);
                i = end;
                continue;
            }
            '{' | '[' => {
                let close = if c == '{' { '}' } else { ']' };
                out.push(c);
                if chars.get(i + 1) == Some(&close) {
                    out.push(close);
                    i += 2;
                    continue;
                }
                let one_line = c == '[' && plain_array(&chars, i);
                inline.push(one_line);
                depth += 1;
                if !one_line {
                    newline(&mut out, depth);
                }
            }
            '}' | ']' => {
                depth = depth.saturating_sub(1);
                if !inline.pop().unwrap_or(false) {
                    newline(&mut out, depth);
                }
                out.push(c);
            }
            ',' => {
                out.push(',');
                if inline.last().copied().unwrap_or(false) {
                    out.push(' ');
                } else {
                    newline(&mut out, depth);
                }
            }
            ':' => out.push_str(": "),
            c => out.push(c),
        }
        i += 1;
    }
    out
}

/// The position after the string that starts at `start` (a `"`).
fn string_end(chars: &[char], start: usize) -> usize {
    let mut i = start + 1;
    while i < chars.len() {
        match chars[i] {
            '\\' => i += 2,
            '"' => return i + 1,
            _ => i += 1,
        }
    }
    chars.len()
}

/// Whether the array that opens at `start` holds no object or array.
fn plain_array(chars: &[char], start: usize) -> bool {
    let mut i = start + 1;
    while i < chars.len() {
        match chars[i] {
            '"' => {
                i = string_end(chars, i);
                continue;
            }
            '{' | '[' => return false,
            ']' => return true,
            _ => {}
        }
        i += 1;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn objects_indent_and_plain_arrays_stay_on_one_line() {
        let text = r#"{"a":1,"b":["x, \"y\"","z"],"c":{"d":null,"e":[]},"f":[{"g":true}]}"#;
        let want = r#"{
  "a": 1,
  "b": ["x, \"y\"", "z"],
  "c": {
    "d": null,
    "e": []
  },
  "f": [
    {
      "g": true
    }
  ]
}"#;
        assert_eq!(pretty(text), want);
    }

    #[test]
    fn the_text_stays_the_same_json() {
        let text = r#"{"error":"Unauthorized","message":"API key required. Get one at /get-api-key","docs":"/api-docs"}"#;
        let a: serde_json::Value = serde_json::from_str(text).unwrap_or_default();
        let b: serde_json::Value = serde_json::from_str(&pretty(text)).unwrap_or_default();
        assert_eq!(a, b);
        assert!(!a.is_null());
    }
}
