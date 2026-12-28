//! Calm, dense desktop components for GPUI: buttons, forms, lists, tables, menus, dialogs and charts, in light and
//! dark.
//!
//! ```no_run
//! use gpui_kit::*;
//! use tilework_gpui::prelude::*;
//!
//! struct Hello {
//!     greeted: bool,
//! }
//!
//! impl Render for Hello {
//!     fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
//!         let c = Theme::of(cx).c;
//!         let greet = cx.listener(|hello, _, _, cx| {
//!             hello.greeted = true;
//!             cx.notify();
//!         });
//!         let column = kit::column()
//!             .child(kit::title_bar("Hello", None, &c))
//!             .child(div().flex().child(Button::new("greet", "Say hello").primary().on_click(greet)))
//!             .children(self.greeted.then(|| kit::empty("Hello to you", &c)));
//!         kit::root(&c).child(kit::page("page", column))
//!     }
//! }
//!
//! fn main() {
//!     gpui_kit::application().with_assets(tilework_gpui::Assets).run(|cx| {
//!         gpui_kit::init(cx);
//!         tilework_gpui::init(cx);
//!         open_window(WindowOptions::default(), cx, |window, cx| {
//!             Theme::follow_system(window, cx);
//!             cx.new(|_| Hello { greeted: false })
//!         })
//!         .detach_and_log_err(cx);
//!     });
//! }
//! ```
//!
//! # Where things are
//!
//! - The crate root has the components with a state or a role of their own, such as [`Button`], [`Field`], [`Choices`],
//!   [`Modal`] and [`Toasts`]. They are made with `new` and changed with methods, and read the theme by themselves.
//! - [`kit`] has the parts of a page: columns, cards, rows and states. Each is a function that takes the [`Colors`] and
//!   returns a gpui element, to which you add children, styles and `on_click`.
//! - [`menu`], [`nav`], [`table`] and [`chart`] have what their names say. [`in_view`] and [`keys`] are for long
//!   lists and the arrow keys.
//! - [`Theme`], [`Palettes`] and [`tokens`] have the colours and sizes. [`Hooks`] and [`Strings`] hold what an app
//!   answers itself: how a number is written, or the words in another language.
//!
//! # Themes
//!
//! [`themes`] has seven, each with every colour for light and dark. An app keeps the id of the one people pick.
//!
//! ```
//! use tilework_gpui::{gpui_kit::App, themes};
//!
//! fn pick(id: &str, cx: &mut App) {
//!     themes::by_id(id).unwrap_or(themes::VIOLET).apply(cx);
//! }
//! ```
//!
//! For colours of your own there is [`Palettes`], and [`contrast::check`] tells which pairs are hard to read. A theme has
//! the sizes and looks of its parts too, its [`Shape`]; [`Theme::set_shape`] gives your own.
//!
//! # Features
//!
//! All are on by default.
//!
//! - `charts`: the module [`chart`].
//! - `fonts`: Inter, built into the app and loaded by [`init`]. It adds 3 MB.
//! - `file-icons`: the module [`file_icon`].

#![forbid(unsafe_code)]
#![deny(missing_docs, missing_debug_implementations)]
#![cfg_attr(docsrs, feature(doc_cfg))]

mod action_bar;
mod board;
mod button;
#[cfg(feature = "charts")]
pub mod chart;
mod choice;
mod colours;
pub mod contrast;
mod days;
pub mod dialog;
mod field;
#[cfg(feature = "file-icons")]
pub mod file_icon;
#[cfg(feature = "file-icons")]
mod file_names;
mod file_picker;
mod filter_bar;
mod fonts;
mod frame;
mod group_header;
mod held;
mod highlight;
mod hooks;
mod icons;
pub mod in_view;
pub mod keys;
pub mod kit;
mod layer;
mod layout;
mod letters;
mod long;
mod mark;
pub mod menu;
mod menu_keys;
pub mod nav;
mod overlay;
mod palette;
pub mod prelude;
mod press;
mod prop;
mod rest;
mod results;
mod reveal;
mod said;
mod search_menu;
mod select_keys;
mod selection;
pub mod shape;
mod sidebar;
mod sizes;
mod slider;
mod strings;
pub mod swipe;
pub mod table;
mod theme;
pub mod themes;
mod timeline;
mod tip;
mod toast;
pub mod tokens;
mod tone;
mod toolbar;

pub use action_bar::ActionBar;
pub use board::{Board, BoardCard, Lane};
pub use button::{Button, IconButton, Link};
pub use choice::{Checkbox, Choice, Choices, Switch};
pub use colours::{Colors, dark, light};
pub use field::{Field, select_state};
pub use file_picker::FilePicker;
pub use filter_bar::{Filter, FilterBar};
pub use frame::{DocTab, DocTabs, Split, StatusItem, code_block, split, status_bar, status_item, window_bar};
/// The version of gpui-kit this crate is built on, for apps that want the same one.
pub use gpui_kit;
pub use group_header::GroupHeader;
pub use hooks::{DateForm, Hooks};
pub use icons::Assets;
pub use layout::PageLayout;
pub use mark::{Avatar, Badge, Divider, Progress, Skeleton, Spinner, Tag, avatars, facts, kbd, stat};
pub use nav::{Accordion, Breadcrumbs, Pagination};
pub use overlay::{Modal, Popover, hover_card, popover};
pub use palette::{Command, CommandPalette};
pub use prop::Prop;
pub use rest::Rest;
pub use search_menu::SearchMenu;
pub use selection::Selection;
pub use shape::Shape;
pub use sidebar::{SideItem, Sidebar};
pub use strings::Strings;
pub use theme::{Mode, Palettes, Theme};
pub use themes::NamedTheme;
pub use timeline::{Moment, Timeline};
pub use toast::{Banner, Toast, Toasts};
pub use tone::Tone;
pub use toolbar::{Toolbar, toolbar};

/// Call once at the start of the app, after `gpui_kit::init`: it loads the fonts, binds the keys of dialogs, rows and
/// charts, and sets the colours of the system's mode.
pub fn init(cx: &mut gpui_kit::App) {
    init_with(Hooks::default(), cx);
}

/// [`init`] for an app that answers some of the hooks itself. See [`Hooks`].
pub fn init_with(hooks: Hooks, cx: &mut gpui_kit::App) {
    hooks::set(hooks);
    fonts::load(cx);
    days::init(cx);
    layer::init(cx);
    held::init(cx);
    dialog::init(cx);
    overlay::init(cx);
    reveal::init(cx);
    keys::init(cx);
    toolbar::init(cx);
    search_menu::init(cx);
    palette::init(cx);
    toast::init(cx);
    menu_keys::init(cx);
    select_keys::init(cx);
    #[cfg(feature = "charts")]
    chart::init(cx);
    Theme::follow(Mode::System, cx.window_appearance(), cx);
}

// The README's example compiles.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct Readme;
