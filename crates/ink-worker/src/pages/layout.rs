//! The data of `templates/base.html`: title, description, canonical
//! address, and the static files of every page.

use super::assets::{self, STYLES};

/// The product name, as `src/lib/product.ts`.
pub const PRODUCT: &str = "Inkoranyamuga y'ikoranabuhanga";

/// The short name in the header.
pub const BRAND: &str = "Inkoranyamuga - IT";

/// The version in the header, as `src/lib/product.ts`.
pub const VERSION: &str = "1.0";

/// The page frame.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Layout {
    /// `<title>`.
    pub title: String,
    /// `<meta name="description">`.
    pub description: String,
    /// The site address, `https://host`, without a trailing `/`.
    pub origin: String,
    /// The path of the canonical address.
    pub path: String,
    /// Whether the page loads the search script.
    pub with_search: bool,
}

impl Layout {
    /// A page frame without the search script.
    pub fn new(
        title: impl Into<String>,
        description: impl Into<String>,
        origin: &str,
        path: &str,
    ) -> Self {
        Self {
            title: title.into(),
            description: description.into(),
            origin: origin.to_owned(),
            path: path.to_owned(),
            with_search: false,
        }
    }

    /// The canonical address.
    pub fn canonical(&self) -> String {
        format!("{}{}", self.origin, self.path)
    }

    /// The style sheets, with their versions.
    pub fn styles(&self) -> Vec<String> {
        STYLES.iter().map(assets::Asset::href).collect()
    }

    /// The blocking start script (text size, `html.js`).
    pub fn start_script(&self) -> String {
        assets::JS_START.href()
    }

    /// The deferred script of the text size, copy buttons and code tabs.
    pub fn ui_script(&self) -> String {
        assets::JS_UI.href()
    }

    /// The deferred script of the live search.
    pub fn search_script(&self) -> String {
        assets::JS_SEARCH.href()
    }

    /// The deferred script of the entry column of the search page.
    pub fn pane_script(&self) -> String {
        assets::JS_PANE.href()
    }

    /// The text font; the address equals the one in `base.css`, so the
    /// preload is used.
    pub fn font_text(&self) -> &'static str {
        assets::FONT_TEXT.path
    }

    /// The font of headwords and titles (preloaded too).
    pub fn font_display(&self) -> &'static str {
        assets::FONT_DISPLAY.path
    }

    /// The icon.
    pub fn favicon(&self) -> String {
        assets::FAVICON.href()
    }

    /// The product name.
    pub fn product(&self) -> &'static str {
        PRODUCT
    }

    /// The short name of the header.
    pub fn brand(&self) -> &'static str {
        BRAND
    }

    /// The product version.
    pub fn version(&self) -> &'static str {
        VERSION
    }
}
