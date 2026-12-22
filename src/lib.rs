//! Calm, dense desktop components for GPUI.

mod colours;
pub mod contrast;
mod fonts;
mod icons;
pub mod tokens;

pub use colours::{Colors, dark, light};
/// The version of gpui-kit this crate is built on, for apps that want the same one.
pub use gpui_kit;
pub use icons::Assets;

/// Call once at the start of the app, after `gpui_kit::init`: it loads the fonts.
pub fn init(cx: &mut gpui_kit::App) {
    fonts::load(cx);
}
