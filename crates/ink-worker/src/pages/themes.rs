//! The colour themes of `src/lib/themes.ts`. Their colours are in
//! `public/assets/css/themes.css`; this list gives the switcher its options
//! and the start script its fallback. The browser keeps the choice in
//! `localStorage` under [`STORAGE_KEY`], the key of the Next.js app.

/// The theme of a first visit.
pub const DEFAULT_THEME: &str = "mobayilo";

/// The `localStorage` key of the chosen theme.
pub const STORAGE_KEY: &str = "inkoranyamuga-theme";

/// One theme.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Theme {
    /// The value of `html[data-theme]`.
    pub id: &'static str,
    /// The name in the switcher.
    pub label: &'static str,
    /// Light text on a dark ground, or the reverse.
    pub dark: bool,
}

const fn theme(id: &'static str, label: &'static str, dark: bool) -> Theme {
    Theme { id, label, dark }
}

/// All themes, in the order of the switcher (dark first).
pub const THEMES: [Theme; 10] = [
    theme("mobayilo", "mobayilo", true),
    theme("vesper", "vesper", true),
    theme("catppuccin", "catppuccin", true),
    theme("tokyo-night", "tokyo night", true),
    theme("gruvbox", "gruvbox", true),
    theme("nord", "nord", true),
    theme("osaka-jade", "osaka jade", true),
    theme("catppuccin-latte", "catppuccin latte", false),
    theme("solarized-light", "solarized light", false),
    theme("rose-pine-dawn", "rose pine dawn", false),
];

/// The themes of one group, with their position in [`THEMES`].
pub fn group(dark: bool) -> Vec<(usize, Theme)> {
    THEMES
        .iter()
        .copied()
        .enumerate()
        .filter(|(_, t)| t.dark == dark)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const CSS: &str = include_str!("../../public/assets/css/themes.css");
    const START: &str = include_str!("../../public/assets/js/start.js");

    #[test]
    fn every_theme_has_its_colours_and_its_label_rule() {
        for t in THEMES {
            let block = format!("html[data-theme=\"{}\"] {{", t.id);
            assert!(CSS.contains(&block), "no colours for {}", t.id);
            let label = format!("html[data-theme=\"{0}\"] [data-theme-label=\"{0}\"]", t.id);
            assert!(CSS.contains(&label), "no label rule for {}", t.id);
        }
        assert_eq!(THEMES[0].id, DEFAULT_THEME);
        assert_eq!(group(true).len() + group(false).len(), THEMES.len());
    }

    #[test]
    fn the_start_script_knows_the_key_and_every_theme() {
        assert!(START.contains(&format!("'{STORAGE_KEY}'")));
        assert!(START.contains(&format!("'{DEFAULT_THEME}'")));
        for t in THEMES {
            assert!(
                START.contains(&format!("'{}'", t.id)),
                "{} unknown to start.js",
                t.id
            );
        }
    }
}
