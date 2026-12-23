//! The query string of the search routes, read as the Next.js routes read
//! it (`URLSearchParams.get` and `parseInt`).

use ink_core::{Order, SearchOptions, js_trim};

/// The parameters of `/api/terms` and `/api/internal/terms`.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct TermsQuery {
    /// `q`; empty when absent.
    pub q: String,
    /// `domain`, as sent.
    pub domain: Option<String>,
    /// `letter`, as sent.
    pub letter: Option<String>,
    /// `page` as `parseInt` reads it; `None` when it is not a number.
    pub page: Option<i64>,
    /// `limit` as `parseInt` reads it; `None` when it is not a number.
    pub limit: Option<i64>,
}

impl TermsQuery {
    /// Reads a query string without its `?`. Like `URLSearchParams.get`,
    /// the first value of a name counts, `+` is a space, and a byte
    /// sequence that is not UTF-8 becomes U+FFFD.
    ///
    /// A `page` or `limit` that is not a number gives the default. The
    /// Next.js app answers error 500 there (map decision N3).
    pub fn parse(query: &str) -> Self {
        let mut out = Self::default();
        let (mut q, mut page, mut limit) = (None, None, None);
        for (name, value) in form_urlencoded::parse(query.as_bytes()) {
            let slot = match &*name {
                "q" => &mut q,
                "domain" => &mut out.domain,
                "letter" => &mut out.letter,
                "page" => &mut page,
                "limit" => &mut limit,
                _ => continue,
            };
            if slot.is_none() {
                *slot = Some(value.into_owned());
            }
        }
        out.q = q.unwrap_or_default();
        out.page = page.as_deref().and_then(parse_int);
        out.limit = limit.as_deref().and_then(parse_int);
        out
    }

    /// The options of `ink_core::Index::search`, in the order of
    /// PostgreSQL: these routes keep the answers of the old app (map
    /// decision D8).
    pub fn options(&self) -> SearchOptions<'_> {
        SearchOptions {
            domain: self.domain.as_deref(),
            letter: self.letter.as_deref(),
            page: self.page,
            limit: self.limit,
            order: Order::Similarity,
        }
    }
}

/// `parseInt(text, 10)` of JavaScript, or `None` where it gives `NaN`:
/// leading white space, an optional sign, then the longest run of ASCII
/// digits (`"2.9"` is 2, `"3abc"` is 3, `"abc"` and `""` are `None`).
/// A number beyond `i64` saturates; JavaScript would give a float there.
pub fn parse_int(text: &str) -> Option<i64> {
    let text = js_trim(text);
    let (negative, rest) = match text.as_bytes().first() {
        Some(b'-') => (true, &text[1..]),
        Some(b'+') => (false, &text[1..]),
        _ => (false, text),
    };
    let digits = rest.bytes().take_while(u8::is_ascii_digit);
    let mut value: i64 = 0;
    let mut any = false;
    for d in digits {
        any = true;
        let d = i64::from(d - b'0');
        value = value.saturating_mul(10).saturating_add(d);
    }
    any.then_some(if negative { -value } else { value })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_int_is_the_javascript_parse_int() {
        let cases = [
            ("1", Some(1)),
            ("  12abc", Some(12)),
            ("\u{A0}\t7", Some(7)),
            ("2.9", Some(2)),
            ("+4", Some(4)),
            ("-5", Some(-5)),
            ("-0", Some(0)),
            ("1e3", Some(1)),
            ("0x10", Some(0)),
            ("", None),
            ("abc", None),
            ("-", None),
            ("+-1", None),
            ("\u{85}1", None),
            ("99999999999999999999999", Some(i64::MAX)),
        ];
        for (text, want) in cases {
            assert_eq!(parse_int(text), want, "{text:?}");
        }
    }

    #[test]
    fn the_first_value_counts_and_text_is_decoded() {
        let query =
            TermsQuery::parse("q=data&q=network&domain=a+b&letter=%C3%A9&page=x&limit=%2010");
        assert_eq!(query.q, "data");
        assert_eq!(query.domain.as_deref(), Some("a b"));
        assert_eq!(query.letter.as_deref(), Some("é"));
        assert_eq!((query.page, query.limit), (None, Some(10)));
        assert_eq!(TermsQuery::parse("q=%FF").q, "\u{FFFD}");
        assert_eq!(TermsQuery::parse(""), TermsQuery::default());
        // An empty value is kept: `?domain=` is not `undefined` in JavaScript.
        assert_eq!(TermsQuery::parse("domain=").domain.as_deref(), Some(""));
    }
}
