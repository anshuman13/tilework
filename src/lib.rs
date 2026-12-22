//! Calm, dense desktop components for GPUI.

mod button;
pub mod chart;
mod choice;
mod colours;
pub mod contrast;
pub mod dialog;
mod field;
pub mod file_icon;
mod fonts;
mod highlight;
mod hooks;
mod icons;
pub mod in_view;
pub mod keys;
pub mod kit;
mod long;
mod mark;
pub mod menu;
pub mod nav;
mod overlay;
mod reveal;
mod strings;
pub mod swipe;
pub mod table;
mod theme;
mod toast;
pub mod tokens;
mod tone;

pub use button::{Button, IconButton, Link};
pub use choice::{Checkbox, Choice, Choices, Switch};
pub use colours::{Colors, dark, light};
pub use field::{Field, select_state};
/// The version of gpui-kit this crate is built on, for apps that want the same one.
pub use gpui_kit;
pub use hooks::{DateForm, Hooks};
pub use icons::Assets;
pub use mark::{Avatar, Badge, Divider, Progress, Skeleton, Spinner, Tag, avatars, facts, kbd};
pub use nav::{Accordion, Breadcrumbs, Pagination};
pub use overlay::{Modal, hover_card, popover};
pub use strings::Strings;
pub use theme::{Mode, Palettes, Theme};
pub use toast::{Banner, Toast, Toasts};
pub use tone::Tone;

/// Call once at the start of the app, after `gpui_kit::init`: it loads the fonts, binds the keys of dialogs, rows and charts, and
/// sets the colours of the system's mode.
pub fn init(cx: &mut gpui_kit::App) {
    init_with(Hooks::default(), cx);
}

/// `init` for an app that answers some of the hooks itself.
pub fn init_with(hooks: Hooks, cx: &mut gpui_kit::App) {
    hooks::set(hooks);
    fonts::load(cx);
    dialog::init(cx);
    overlay::init(cx);
    keys::init(cx);
    chart::init(cx);
    Theme::follow(Mode::System, cx.window_appearance(), cx);
}
