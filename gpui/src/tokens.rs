//! Sizes, spaces, radii and font names. Take them from here instead of typing a number.

use gpui_kit::{FontFeatures, Pixels, px};

/// Times, counts and other meta text.
pub const TEXT_META: Pixels = px(12.);
/// Secondary text in rows.
pub const TEXT_SMALL: Pixels = px(13.);
/// Text of controls and rows.
pub const TEXT_BODY: Pixels = px(14.);
/// Title of a section or dialog.
pub const TEXT_TITLE: Pixels = px(16.);
/// Longer running text.
pub const TEXT_READING: Pixels = px(14.);
/// Headline over longer text.
pub const TEXT_HEADLINE: Pixels = px(16.);
/// Title of a part of longer text.
pub const TEXT_HEADING: Pixels = px(20.);
/// Title of a page.
pub const TEXT_LARGE_TITLE: Pixels = px(28.);
/// Code and terminal text.
pub const CODE: Pixels = px(13.);
/// Font of the interface, loaded by [`init`](crate::init) with the feature `fonts`. Without the feature the app loads
/// it, or the system's font takes its place.
pub const FONT_UI: &str = "Inter";
/// Font of code: the one the system has.
#[cfg(target_os = "macos")]
pub const FONT_CODE: &str = ".SF NS Mono";
/// Font of code: the one the system has.
#[cfg(target_os = "windows")]
pub const FONT_CODE: &str = "Consolas";
/// Font of code: the one the system has.
#[cfg(not(any(target_os = "macos", target_os = "windows")))]
pub const FONT_CODE: &str = "DejaVu Sans Mono";

/// Digits of one width, for `font_features`: numbers that stand under each other line up, and one that changes keeps its
/// width.
pub fn even_digits() -> FontFeatures {
    FontFeatures([("tnum".to_owned(), 1)].to_vec().into())
}

/// Between two parts of one mark.
pub const SPACE_2: Pixels = px(2.);
/// Between an icon and its count.
pub const SPACE_4: Pixels = px(4.);
/// Between an icon and its label.
pub const SPACE_6: Pixels = px(6.);
/// Between controls, and inside a row.
pub const SPACE_8: Pixels = px(8.);
/// Inside a card or menu.
pub const SPACE_12: Pixels = px(12.);
/// Around the content of a panel.
pub const SPACE_16: Pixels = px(16.);
/// Between sections.
pub const SPACE_24: Pixels = px(24.);

/// Between the parts of a page, and at both sides of it.
pub const SPACE_32: Pixels = px(32.);
/// Before a heading in text that is read.
pub const SPACE_40: Pixels = px(40.);
/// Under the last part of a page.
pub const SPACE_48: Pixels = px(48.);

/// Height of a row in a tree.
pub const H_TREE: Pixels = px(24.);
/// Height of a row in a side list.
pub const H_NAV: Pixels = px(28.);
/// Height of a button or field.
pub const H_CONTROL: Pixels = px(28.);
/// Height of the header of a panel.
pub const H_HEADER: Pixels = px(35.);
/// Height of a row in a list or table.
pub const ROW_H: Pixels = px(40.);

/// Side of an icon in a button.
pub const ICON: Pixels = px(14.);
/// Side of an icon inside a mark or after a label.
pub const ICON_SMALL: Pixels = px(12.);
/// Side of a check, and height of a switch.
pub const MARK: Pixels = px(18.);
/// Height of a pill or badge.
pub const H_PILL: Pixels = px(20.);
/// Width of a line between things.
pub const LINE: Pixels = px(1.);
/// Width of a dialog.
pub const W_DIALOG: Pixels = px(400.);

/// How much is left of a control that cannot be used.
pub const OFF: f32 = 0.4;
/// How much of its tone a tinted surface has.
pub const TINT: f32 = 0.1;

/// Corner of a row.
pub const R_ROW: Pixels = px(4.);
/// Corner of a button or field.
pub const R_CONTROL: Pixels = px(8.);
/// Corner of a menu.
pub const R_MENU: Pixels = px(8.);
/// Corner of a dialog.
pub const R_DIALOG: Pixels = px(12.);
/// Corner of a card.
pub const R_CARD: Pixels = px(12.);
