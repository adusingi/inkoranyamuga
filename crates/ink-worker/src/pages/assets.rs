//! The static files of `public/` and their addresses.
//!
//! Workers static assets serve `public/` before the Worker runs
//! (`wrangler.jsonc`, `assets`); `public/_headers` makes `/assets/*`
//! immutable for a year. So each address carries `?v=` with a hash of the
//! file, computed when the Worker is compiled: a changed file gets a new
//! address, and no build step renames files.

/// FNV-1a, 32 bits, of the bytes: enough to tell versions of one file apart.
const fn fnv1a(bytes: &[u8]) -> u32 {
    let mut hash: u32 = 0x811c_9dc5;
    let mut i = 0;
    while i < bytes.len() {
        hash ^= bytes[i] as u32;
        hash = hash.wrapping_mul(0x0100_0193);
        i += 1;
    }
    hash
}

macro_rules! assets {
    ($($name:ident = $path:literal;)*) => {
        $(
            #[doc = concat!("`/", $path, "`")]
            pub const $name: Asset = Asset {
                path: concat!("/", $path),
                hash: fnv1a(include_bytes!(concat!("../../public/", $path))),
            };
        )*
    };
}

/// One file of `public/`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Asset {
    /// The path from the site root.
    pub path: &'static str,
    /// The hash of the content.
    pub hash: u32,
}

impl Asset {
    /// The address with its version, for `href` and `src`.
    pub fn href(&self) -> String {
        format!("{}?v={:08x}", self.path, self.hash)
    }
}

assets! {
    CSS_BASE = "assets/css/base.css";
    CSS_TOKENS = "assets/css/tokens.css";
    CSS_CHROME = "assets/css/chrome.css";
    CSS_CONTROLS = "assets/css/controls.css";
    CSS_BAND = "assets/css/band.css";
    CSS_SEARCH = "assets/css/search.css";
    CSS_PAGES = "assets/css/pages.css";
    CSS_DOCS = "assets/css/docs.css";
    CSS_CODE = "assets/css/code.css";
    CSS_ACCOUNT = "assets/css/account.css";
    CSS_GUIDE = "assets/css/guide.css";
    CSS_JOBS = "assets/css/jobs.css";
    JS_START = "assets/js/start.js";
    JS_UI = "assets/js/ui.js";
    JS_SEARCH = "assets/js/search.js";
    JS_PANE = "assets/js/pane.js";
    JS_CONFIRM = "assets/js/confirm.js";
    FONT_TEXT = "assets/fonts/atkinson-hyperlegible-next-latin-v2001.woff2";
    FONT_DISPLAY = "assets/fonts/cormorant-garamond-latin-v4001.woff2";
    FAVICON = "favicon.ico";
}

/// The style sheets of every page, in order.
pub const STYLES: [Asset; 12] = [
    CSS_TOKENS,
    CSS_BASE,
    CSS_CHROME,
    CSS_CONTROLS,
    CSS_BAND,
    CSS_SEARCH,
    CSS_PAGES,
    CSS_DOCS,
    CSS_CODE,
    CSS_ACCOUNT,
    CSS_GUIDE,
    CSS_JOBS,
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_address_changes_with_the_content() {
        assert_ne!(fnv1a(b"a{color:red}"), fnv1a(b"a{color:blue}"));
        assert_eq!(fnv1a(b""), 0x811c_9dc5);
        assert_eq!(fnv1a(b"a"), 0xe40c_292c);
        assert!(CSS_BASE.href().starts_with("/assets/css/base.css?v="));
        assert_eq!(CSS_BASE.href().len(), "/assets/css/base.css?v=".len() + 8);
    }

    #[test]
    fn the_fonts_are_named_in_the_style_sheet_with_their_licences() {
        let css = include_str!("../../public/assets/css/base.css");
        // The code font is not preloaded, so it has no constant.
        let code = "/assets/fonts/inconsolata-latin-v3001.woff2";
        assert!(
            !include_bytes!("../../public/assets/fonts/inconsolata-latin-v3001.woff2").is_empty()
        );
        for path in [FONT_TEXT.path, FONT_DISPLAY.path, code] {
            assert!(css.contains(path), "{path} is not in base.css");
        }
        let licences = [
            include_str!("../../public/assets/fonts/atkinson-hyperlegible-next-OFL.txt"),
            include_str!("../../public/assets/fonts/cormorant-garamond-OFL.txt"),
            include_str!("../../public/assets/fonts/inconsolata-OFL.txt"),
        ];
        for text in licences {
            assert!(text.contains("SIL Open Font License, Version 1.1"));
        }
    }

    #[test]
    fn static_files_are_immutable_and_never_sniffed() {
        let headers = include_str!("../../public/_headers");
        assert!(headers.contains("/assets/*"));
        assert!(headers.contains("Cache-Control: public, max-age=31536000, immutable"));
        assert!(headers.contains("X-Content-Type-Options: nosniff"));
    }
}
