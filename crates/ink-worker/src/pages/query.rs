//! The address of the search page: `/?q=…&letter=…&domain=…&page=…`.
//! The same parameters make the result fragment `/results?…` that the
//! script fetches, so a result can be shared and works without script.

use crate::params::parse_int;

/// The search state that an address holds.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SearchQuery {
    /// The typed query, as sent.
    pub q: String,
    /// One letter `A`–`Z`; `None` is "All".
    pub letter: Option<char>,
    /// The domain name; empty is all domains.
    pub domain: String,
    /// The page from 1.
    pub page: i64,
}

impl SearchQuery {
    /// Reads a query string without `?`. The first value of a name counts;
    /// a letter other than one ASCII letter is "All"; a page that is not a
    /// number above 0 is 1.
    pub fn parse(query: &str) -> Self {
        let (mut q, mut letter, mut domain, mut page) = (None, None, None, None);
        for (name, value) in form_urlencoded::parse(query.as_bytes()) {
            let slot = match &*name {
                "q" => &mut q,
                "letter" => &mut letter,
                "domain" => &mut domain,
                "page" => &mut page,
                _ => continue,
            };
            if slot.is_none() {
                *slot = Some(value.into_owned());
            }
        }
        let letter = letter.and_then(|l| {
            let mut chars = l.chars();
            match (chars.next(), chars.next()) {
                (Some(c), None) if c.is_ascii_alphabetic() => Some(c.to_ascii_uppercase()),
                _ => None,
            }
        });
        Self {
            q: q.unwrap_or_default(),
            letter,
            domain: domain.unwrap_or_default(),
            page: page.as_deref().and_then(parse_int).unwrap_or(1).max(1),
        }
    }

    /// Whether the query has text other than white space; a search then
    /// ignores the letter.
    pub fn searching(&self) -> bool {
        !ink_core::js_trim(&self.q).is_empty()
    }

    /// The letter that counts: none while searching.
    pub fn active_letter(&self) -> Option<char> {
        if self.searching() { None } else { self.letter }
    }

    /// The query string of this state, without defaults: no empty `q`, no
    /// letter while searching, no empty domain, no page 1.
    pub fn to_query(&self) -> String {
        let mut out = form_urlencoded::Serializer::new(String::new());
        if !self.q.is_empty() {
            out.append_pair("q", &self.q);
        }
        if let Some(letter) = self.active_letter() {
            out.append_pair("letter", letter.encode_utf8(&mut [0; 4]));
        }
        if !self.domain.is_empty() {
            out.append_pair("domain", &self.domain);
        }
        if self.page > 1 {
            out.append_pair("page", &self.page.to_string());
        }
        out.finish()
    }

    /// The address of this state on `path`: `path` alone without
    /// parameters.
    pub fn href(&self, path: &str) -> String {
        let query = self.to_query();
        if query.is_empty() {
            path.to_owned()
        } else {
            format!("{path}?{query}")
        }
    }

    /// The same state on another page.
    pub fn with_page(&self, page: i64) -> Self {
        Self {
            page,
            ..self.clone()
        }
    }

    /// The state after a click on a letter (`None` is "All"): the query
    /// is cleared, the domain stays, page 1. As the old search box does.
    pub fn with_letter(&self, letter: Option<char>) -> Self {
        Self {
            q: String::new(),
            letter,
            domain: self.domain.clone(),
            page: 1,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_address_is_read_with_defaults() {
        let s = SearchQuery::parse("q=data+base&letter=b&domain=Ikoranabuhanga&page=3&q=x");
        assert_eq!(s.q, "data base");
        assert_eq!(s.letter, Some('B'));
        assert_eq!(s.domain, "Ikoranabuhanga");
        assert_eq!(s.page, 3);
        assert_eq!(
            SearchQuery::parse(""),
            SearchQuery {
                page: 1,
                ..SearchQuery::default()
            }
        );
        for bad in [
            "letter=ALL",
            "letter=",
            "letter=ab",
            "letter=%C3%A9",
            "letter=1",
        ] {
            assert_eq!(SearchQuery::parse(bad).letter, None, "{bad}");
        }
        for (page, want) in [
            ("page=0", 1),
            ("page=-4", 1),
            ("page=abc", 1),
            ("page=2x", 2),
        ] {
            assert_eq!(SearchQuery::parse(page).page, want, "{page}");
        }
    }

    #[test]
    fn an_address_is_written_without_defaults() {
        let s = SearchQuery::parse("q=ré seau&letter=B&domain=a+%26+b&page=2");
        // While searching, the letter does not count and is not written.
        assert_eq!(s.to_query(), "q=r%C3%A9+seau&domain=a+%26+b&page=2");
        assert_eq!(s.active_letter(), None);
        assert_eq!(s.with_page(1).href("/"), "/?q=r%C3%A9+seau&domain=a+%26+b");
        assert_eq!(
            s.with_letter(Some('K')).href("/"),
            "/?letter=K&domain=a+%26+b"
        );
        assert_eq!(SearchQuery::parse("q=+").active_letter(), None);
        assert_eq!(
            SearchQuery::parse("q=+&letter=c").active_letter(),
            Some('C')
        );
        assert_eq!(SearchQuery::default().href("/"), "/");
    }
}
