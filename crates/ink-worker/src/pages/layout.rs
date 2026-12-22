//! The data of `templates/base.html`: title, description, canonical
//! address, and the static files of every page.

use super::assets::{self, STYLES};
use super::themes::{self, THEMES, Theme};

/// The product name, as `src/lib/product.ts`.
pub const PRODUCT: &str = "Inkoranyamuga y'ikoranabuhanga";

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

    /// The `localStorage` key of the theme, for the switcher script.
    pub fn storage_key(&self) -> &'static str {
        themes::STORAGE_KEY
    }

    /// The theme of the HTML before the start script runs.
    pub fn default_theme(&self) -> &'static str {
        themes::DEFAULT_THEME
    }

    /// The style sheets, with their versions.
    pub fn styles(&self) -> Vec<String> {
        STYLES.iter().map(assets::Asset::href).collect()
    }

    /// The blocking start script (theme, text size).
    pub fn start_script(&self) -> String {
        assets::JS_START.href()
    }

    /// The deferred script of the theme switcher, text size and code tabs.
    pub fn ui_script(&self) -> String {
        assets::JS_UI.href()
    }

    /// The deferred script of the live search.
    pub fn search_script(&self) -> String {
        assets::JS_SEARCH.href()
    }

    /// The display font; the address equals the one in `base.css`, so the
    /// preload is used.
    pub fn font_display(&self) -> &'static str {
        assets::FONT_DISPLAY.path
    }

    /// The text font.
    pub fn font_mono(&self) -> &'static str {
        assets::FONT_MONO.path
    }

    /// The icon.
    pub fn favicon(&self) -> String {
        assets::FAVICON.href()
    }

    /// The product name.
    pub fn product(&self) -> &'static str {
        PRODUCT
    }

    /// The product version.
    pub fn version(&self) -> &'static str {
        VERSION
    }

    /// All themes.
    pub fn themes(&self) -> &'static [Theme] {
        &THEMES
    }

    /// The themes by group, with their positions.
    pub fn theme_groups(&self) -> Vec<(&'static str, Vec<(usize, Theme)>)> {
        vec![
            ("dark", themes::group(true)),
            ("light", themes::group(false)),
        ]
    }
}
