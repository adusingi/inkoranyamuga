//! The `Debug` of the page types. It shows the kind, the status, the
//! header names and the lengths only: a query can hold an address or a
//! sign-in token, an id is typed by the client, and the body of the key
//! page holds a new key.

use super::{Page, PageReply, PageRequest};

impl std::fmt::Debug for Page {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let (kind, bytes) = match self {
            Self::Home(query) => ("Home", Some(query.len())),
            Self::Results(query) => ("Results", Some(query.len())),
            Self::Entry(id) => ("Entry", Some(id.len())),
            Self::About => ("About", None),
            Self::Guide(_) => ("Guide", None),
            Self::Setup => ("Setup", None),
            Self::Doc(_) => ("Doc", None),
            Self::Sitemap => ("Sitemap", None),
            Self::Robots => ("Robots", None),
            Self::NotFound => ("NotFound", None),
            Self::MethodNotAllowed => ("MethodNotAllowed", None),
        };
        let mut out = f.debug_struct(kind);
        if let Some(bytes) = bytes {
            out.field("bytes", &bytes);
        }
        out.finish()
    }
}

impl std::fmt::Debug for PageRequest<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PageRequest")
            .field("method", &self.method)
            .field("path_bytes", &self.path.len())
            .field("query_bytes", &self.query.len())
            .field("origin", &self.origin)
            .finish()
    }
}

impl std::fmt::Debug for PageReply {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let names: Vec<&str> = self.headers.iter().map(|(name, _)| *name).collect();
        f.debug_struct("PageReply")
            .field("status", &self.status)
            .field("headers", &names)
            .field("body_bytes", &self.body.len())
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn debug_shows_no_query_no_id_and_no_body() {
        let secret = "ink_live_SECRETSECRETSECRETSECRETSECRET12";
        let query = format!("email=a%40example.org&token={secret}");
        let request = PageRequest {
            method: "GET",
            path: "/entry/x",
            query: &query,
            origin: "https://ink.test",
        };
        let reply = PageReply {
            status: 200,
            headers: vec![("cache-control", "no-store")],
            body: format!("<input value=\"{secret}\">"),
        };
        let page = Page::Home(query.clone());
        let entry = Page::Entry(secret.to_owned());
        for text in [
            format!("{request:?}"),
            format!("{reply:?}"),
            format!("{page:?}"),
            format!("{entry:?}"),
        ] {
            assert!(
                !text.contains("SECRET") && !text.contains("example"),
                "{text}"
            );
        }
        assert!(format!("{reply:?}").contains("cache-control"));
    }
}
