//! Coloured file and folder icons: the file-icons palette, its brand glyphs (`fileicons/`) and the matching codicon
//! elsewhere.

use gpui_kit::*;

use crate::file_names::{FILE, FILES, FOLDER, FOLDERS};

/// A glyph under fileicons/ or a codicon name, and its colour.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Kind {
    /// A file under `fileicons/`, without its ending, and the colour as 0xrrggbb.
    Glyph(&'static str, u32),
    /// A codicon, and the colour as 0xrrggbb.
    Icon(&'static str, u32),
}

// Which names an icon or a colour is for. One of the lists has to fit.
pub(crate) struct Rule<T> {
    // The name, with or without its last ending.
    pub named: &'static [&'static str],
    pub is: &'static [&'static str],
    pub starts: &'static [&'static str],
    pub ends: &'static [&'static str],
    pub has: &'static [&'static str],
    pub gives: T,
}

impl<T: Copy> Rule<T> {
    fn fits(&self, name: &str) -> bool {
        let stem = name.rsplit_once('.').map_or(name, |(stem, _)| stem);
        self.named.iter().any(|n| *n == name || *n == stem)
            || self.is.contains(&name)
            || self.starts.iter().any(|s| name.starts_with(s))
            || self.ends.iter().any(|e| name.ends_with(e))
            || self.has.iter().any(|h| name.contains(h))
    }

    fn first(rules: &[Self], name: &str) -> Option<T> {
        rules.iter().find(|rule| rule.fits(name)).map(|rule| rule.gives)
    }
}

/// The icon of a file by its name or path, without drawing it.
///
/// ```
/// use tilework_gpui::file_icon::{self, Kind};
/// assert!(matches!(file_icon::kind_of("src/main.py"), Kind::Glyph("python", _)));
/// assert!(matches!(file_icon::kind_of("notes.pdf"), Kind::Icon("file-pdf", _)));
/// ```
pub fn kind_of(name: &str) -> Kind {
    let base = name.rsplit('/').next().unwrap_or(name).to_lowercase();
    Rule::first(FILES, &base).unwrap_or(FILE)
}

/// The colour of a folder by its name, as 0xrrggbb.
///
/// ```
/// use tilework_gpui::file_icon;
/// assert_eq!(file_icon::folder_color("docs"), file_icon::folder_color("Wiki"));
/// ```
pub fn folder_color(name: &str) -> u32 {
    Rule::first(FOLDERS, &name.to_lowercase()).unwrap_or(FOLDER)
}

/// The 16px icon for a file, or a folder (open or shut).
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// use tilework_gpui::file_icon;
/// # fn example() -> impl IntoElement {
/// div()
///     .child(file_icon::icon("src", true, false))
///     .child(file_icon::icon("main.py", false, false))
/// # }
/// ```
pub fn icon(name: &str, dir: bool, open: bool) -> Svg {
    let (path, color): (SharedString, u32) = if dir {
        let f = if open { "folder-open" } else { "folder" };
        (format!("fileicons/{f}.svg").into(), folder_color(name))
    } else {
        match kind_of(name) {
            Kind::Glyph(g, c) => (format!("fileicons/{g}.svg").into(), c),
            Kind::Icon(i, c) => (crate::icons::path(i), c),
        }
    };
    svg().path(path).size(px(16.)).flex_none().text_color(rgb(color))
}
