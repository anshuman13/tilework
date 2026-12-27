//! The ready themes, each with a full set of colours for light and dark and the shapes of the parts. An app lets people pick one by its name and
//! keeps the id.
use gpui_kit::App;

use crate::colours::Colors;
use crate::shape::Shape;
use crate::theme::{Palettes, Theme};

mod named;
pub use named::*;

/// A ready theme. Take one of [`ALL`], or find it again by its id with [`by_id`].
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example(saved: &str, window: &mut Window, cx: &mut App) {
/// let theme = themes::by_id(saved).unwrap_or(themes::VIOLET);
/// theme.apply(cx);
/// Theme::sync_components(window, cx);
/// # }
/// ```
#[derive(Clone, Copy, Debug)]
pub struct NamedTheme {
    id: &'static str,
    name: &'static str,
    dark: fn() -> Colors,
    light: fn() -> Colors,
    shape: fn() -> Shape,
}

impl NamedTheme {
    /// What an app keeps in its settings, such as "rose". It stays the same in later versions, on the phone too.
    pub const fn id(&self) -> &'static str {
        self.id
    }

    /// What people see where they pick a theme, such as "Rose".
    pub const fn name(&self) -> &'static str {
        self.name
    }

    /// Its colours in dark and light.
    pub fn palettes(&self) -> Palettes {
        Palettes {
            dark: (self.dark)(),
            light: (self.light)(),
        }
    }

    /// The sizes and looks of its parts, the same in dark and light.
    pub fn shape(&self) -> Shape {
        (self.shape)()
    }

    /// Shows the app in this theme, with its colours and its shape, from now on and in both modes. Call it after [`init`](crate::init), and
    /// [`Theme::sync_components`](crate::Theme::sync_components) after it.
    ///
    /// # Panics
    ///
    /// When [`init`](crate::init) has not run.
    pub fn apply(&self, cx: &mut App) {
        Theme::set(self.palettes(), cx);
        Theme::set_shape(self.shape(), cx);
    }
}

impl PartialEq for NamedTheme {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

impl Eq for NamedTheme {}

/// The theme with this id, or none when no version of the library has it. "graphite" gives [`LINEAR`], which took its place.
pub fn by_id(id: &str) -> Option<NamedTheme> {
    let id = if id == "graphite" { "linear" } else { id };
    ALL.into_iter().find(|t| t.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contrast::check;

    #[test]
    fn every_theme_is_readable() {
        for theme in ALL {
            let Palettes { dark, light } = theme.palettes();
            assert_eq!(check(&dark), [], "{}, dark", theme.name);
            assert_eq!(check(&light), [], "{}, light", theme.name);
        }
    }

    #[test]
    fn ids_find_their_theme() {
        let ids = ALL.map(|t| t.id());
        assert_eq!(ids, ["violet", "rose", "blue", "teal", "orange", "linear", "ink"]);
        assert!(ALL.iter().all(|t| by_id(t.id()) == Some(*t)));
        assert_eq!(by_id("graphite"), Some(LINEAR));
        assert_eq!(by_id("Rose"), None);
    }

    #[test]
    fn a_theme_is_more_than_an_accent() {
        for theme in &ALL[1..] {
            for (own, violet) in [
                (theme.palettes().dark, crate::dark()),
                (theme.palettes().light, crate::light()),
            ] {
                assert_ne!(own.accent, violet.accent, "{}", theme.name);
                assert_ne!(own.list_selected, violet.list_selected, "{}", theme.name);
                assert_ne!(own.surf_sidebar, violet.surf_sidebar, "{}", theme.name);
                assert_ne!(own.fg_muted, violet.fg_muted, "{}", theme.name);
            }
        }
    }
}
