//! SQL literals for the seed file. D1 runs SQLite, so a text literal is
//! the text between single quotes, with each `'` written twice.

use std::fmt::Write;

/// The largest SQL statement that D1 accepts, in bytes
/// (<https://developers.cloudflare.com/d1/platform/limits/>).
pub const MAX_STATEMENT_BYTES: usize = 100_000;

/// A value of one column.
pub enum Value<'a> {
    /// `NULL`.
    Null,
    /// An integer.
    Int(i64),
    /// A text.
    Text(&'a str),
}

impl From<Option<i32>> for Value<'_> {
    fn from(value: Option<i32>) -> Self {
        value.map_or(Value::Null, |n| Value::Int(n.into()))
    }
}

impl<'a> From<&'a str> for Value<'a> {
    fn from(text: &'a str) -> Self {
        Value::Text(text)
    }
}

impl<'a> From<Option<&'a str>> for Value<'a> {
    fn from(text: Option<&'a str>) -> Self {
        text.map_or(Value::Null, Value::Text)
    }
}

impl From<u32> for Value<'_> {
    fn from(n: u32) -> Self {
        Value::Int(n.into())
    }
}

/// Writes `value` as a SQL literal.
pub fn push(out: &mut String, value: &Value<'_>) {
    match value {
        Value::Null => out.push_str("NULL"),
        Value::Int(n) => {
            let _ = write!(out, "{n}");
        }
        Value::Text(text) => {
            out.push('\'');
            for c in text.chars() {
                if c == '\'' {
                    out.push('\'');
                }
                out.push(c);
            }
            out.push('\'');
        }
    }
}

/// `INSERT INTO table (columns) VALUES (values) ON CONFLICT (key) DO
/// UPDATE …`, which writes the row only when it is new or different: a
/// second run of the same statement changes nothing.
pub fn upsert(table: &str, columns: &[&str], values: &[Value<'_>]) -> String {
    let mut out = format!("INSERT INTO {table} ({}) VALUES (", columns.join(", "));
    for (i, value) in values.iter().enumerate() {
        if i > 0 {
            out.push_str(", ");
        }
        push(&mut out, value);
    }
    let (key, rest) = columns
        .split_first()
        .map_or(("", &[][..]), |(k, r)| (*k, r));
    let set: Vec<String> = rest.iter().map(|c| format!("{c} = excluded.{c}")).collect();
    let old: Vec<String> = rest.iter().map(|c| format!("{table}.{c}")).collect();
    let new: Vec<String> = rest.iter().map(|c| format!("excluded.{c}")).collect();
    let _ = write!(
        out,
        ") ON CONFLICT ({key}) DO UPDATE SET {} WHERE ({}) IS NOT ({});",
        set.join(", "),
        old.join(", "),
        new.join(", ")
    );
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn literals() {
        let mut out = String::new();
        for value in [Value::Null, Value::Int(-3), Value::Text("by’i 'x' ''")] {
            push(&mut out, &value);
            out.push(' ');
        }
        assert_eq!(out, "NULL -3 'by’i ''x'' ''''' ");
    }

    #[test]
    fn upsert_writes_only_a_changed_row() {
        let sql = upsert(
            "t",
            &["id", "a", "b"],
            &[1u32.into(), "x".into(), Value::Null],
        );
        assert_eq!(
            sql,
            "INSERT INTO t (id, a, b) VALUES (1, 'x', NULL) ON CONFLICT (id) DO UPDATE \
             SET a = excluded.a, b = excluded.b WHERE (t.a, t.b) IS NOT (excluded.a, excluded.b);"
        );
    }
}
