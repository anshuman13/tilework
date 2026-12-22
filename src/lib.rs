//! Calm, dense desktop components for GPUI.

mod colours;
pub mod contrast;
mod fonts;
mod highlight;
mod hooks;
mod icons;
mod theme;
pub mod tokens;

pub use colours::{Colors, dark, light};
/// The version of gpui-kit this crate is built on, for apps that want the same one.
pub use gpui_kit;
pub use hooks::Hooks;
pub use icons::Assets;
pub use theme::{Mode, Palettes, Theme};

/// Call once at the start of the app, after `gpui_kit::init`: it loads the fonts and sets the colours of the system's mode.
pub fn init(cx: &mut gpui_kit::App) {
    init_with(Hooks::default(), cx);
}

/// `init` for an app that answers some of the hooks itself.
pub fn init_with(hooks: Hooks, cx: &mut gpui_kit::App) {
    hooks::set(hooks);
    fonts::load(cx);
    Theme::follow(Mode::System, cx.window_appearance(), cx);
}
