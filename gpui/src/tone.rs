use gpui_kit::Hsla;

use crate::colours::Colors;

/// What a mark, banner or toast is about, which gives it its colour and icon.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example(c: &Colors) -> impl IntoElement {
/// kit::icon("info", tokens::ICON, Tone::Info.color(c))
/// # }
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Tone {
    /// Nothing to act on.
    #[default]
    Neutral,
    /// Something to know.
    Info,
    /// It worked.
    Ok,
    /// Something to look at.
    Warn,
    /// It failed.
    Err,
}

impl Tone {
    /// Its colour in these colours.
    pub fn color(self, c: &Colors) -> Hsla {
        match self {
            Self::Neutral => c.fg_muted,
            Self::Info => c.hue_blue,
            Self::Ok => c.ok,
            Self::Warn => c.warn,
            Self::Err => c.err,
        }
    }

    pub(crate) fn icon(self) -> &'static str {
        match self {
            Self::Neutral | Self::Info => "info",
            Self::Ok => "pass",
            Self::Warn => "warning",
            Self::Err => "error",
        }
    }
}
