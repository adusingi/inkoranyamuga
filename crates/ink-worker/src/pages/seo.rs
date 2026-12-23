//! `robots.txt` and `sitemap.xml`.

use super::{docs, guide};

/// `robots.txt`: everything may be indexed but the result fragment.
pub fn robots(origin: &str) -> String {
    format!("User-agent: *\nAllow: /\nDisallow: /results\n\nSitemap: {origin}/sitemap.xml\n")
}

/// XML text: `&`, `<`, `>`, `"` and `'` escaped.
fn xml(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            c => out.push(c),
        }
    }
    out
}

/// `sitemap.xml`: the text pages, the guide, the API pages and every entry.
pub fn sitemap(origin: &str, entry_ids: &[&str]) -> String {
    let fixed = ["/", "/about", "/contact", "/get-api-key"];
    let entries = entry_ids.iter().map(|id| format!("/entry/{id}"));
    let paths = fixed
        .into_iter()
        .map(str::to_owned)
        .chain(guide::paths().map(str::to_owned))
        .chain(docs::paths().map(str::to_owned))
        .chain(entries);
    let mut out = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n",
    );
    for path in paths {
        out.push_str("<url><loc>");
        out.push_str(&xml(&format!("{origin}{path}")));
        out.push_str("</loc></url>\n");
    }
    out.push_str("</urlset>\n");
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sitemap_lists_pages_and_entries_escaped() {
        let map = sitemap("https://x.test", &["rcha-it-000001", "a&b"]);
        assert!(map.contains("<loc>https://x.test/</loc>"));
        assert!(map.contains("<loc>https://x.test/api-docs/reference/legacy</loc>"));
        assert!(map.contains("<loc>https://x.test/guide</loc>"));
        assert!(map.contains("<loc>https://x.test/guide/explain-a-concept</loc>"));
        assert!(map.contains("<loc>https://x.test/entry/rcha-it-000001</loc>"));
        assert!(map.contains("<loc>https://x.test/entry/a&amp;b</loc>"));
        assert!(map.ends_with("</urlset>\n"));
    }

    #[test]
    fn robots_points_at_the_sitemap() {
        assert!(robots("https://x.test").contains("Sitemap: https://x.test/sitemap.xml"));
    }
}
