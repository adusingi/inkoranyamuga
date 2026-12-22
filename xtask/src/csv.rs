//! A small reader for the CSV that `psql \copy … WITH (FORMAT csv,
//! HEADER true)` writes (RFC 4180): fields split by commas, a field in
//! double quotes may hold commas, line breaks and `""` for one quote.

/// The records of `text`, each a list of fields. `None` when a quote is
/// not closed or a quoted field has text after its closing quote.
pub fn records(text: &str) -> Option<Vec<Vec<String>>> {
    let mut out = Vec::new();
    let mut record = Vec::new();
    let mut field = String::new();
    let mut chars = text.chars().peekable();
    let mut quoted = false;
    let mut was_quoted = false;
    while let Some(c) = chars.next() {
        if quoted {
            match c {
                '"' if chars.peek() == Some(&'"') => {
                    chars.next();
                    field.push('"');
                }
                '"' => quoted = false,
                c => field.push(c),
            }
            continue;
        }
        match c {
            '"' if field.is_empty() && !was_quoted => {
                quoted = true;
                was_quoted = true;
            }
            ',' => {
                record.push(std::mem::take(&mut field));
                was_quoted = false;
            }
            '\r' if chars.peek() == Some(&'\n') => {}
            '\n' => {
                record.push(std::mem::take(&mut field));
                out.push(std::mem::take(&mut record));
                was_quoted = false;
            }
            _ if was_quoted => return None,
            c => field.push(c),
        }
    }
    if quoted {
        return None;
    }
    if !field.is_empty() || !record.is_empty() || was_quoted {
        record.push(field);
        out.push(record);
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_and_quoted_fields() {
        let text = "a,b,c\r\n1,\"x, \"\"y\"\"\nz\",\n\"\",2,3";
        assert_eq!(
            records(text),
            Some(vec![
                vec!["a".into(), "b".into(), "c".into()],
                vec!["1".into(), "x, \"y\"\nz".into(), String::new()],
                vec![String::new(), "2".into(), "3".into()],
            ])
        );
        assert_eq!(records("a\n"), Some(vec![vec!["a".to_owned()]]));
    }

    #[test]
    fn broken_quotes_are_refused() {
        assert_eq!(records("\"open"), None);
        assert_eq!(records("\"a\"b,c"), None);
    }
}
